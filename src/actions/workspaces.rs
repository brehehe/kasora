use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Business, BusinessMember, Category, ChartOfAccount, Permission, Role, RolePermission, User};

pub const ACTIVE_BUSINESS_SESSION_KEY: &str = "active_business_id";

#[derive(Clone, Debug, Serialize)]
pub struct WorkspaceSummary {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub business_type: String,
    pub industry: String,
    pub currency: String,
    pub timezone: String,
    pub role_name: String,
    pub role_label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct WorkspaceContext {
    pub active_business: WorkspaceSummary,
    pub businesses: Vec<WorkspaceSummary>,
    pub permissions: Vec<String>,
}

impl WorkspaceContext {
    pub fn has_permission(&self, key: &str) -> bool {
        self.permissions.iter().any(|p| p == key)
    }
}

struct RoleSeed {
    name: &'static str,
    label: &'static str,
    permissions: &'static [&'static str],
}

const ALL_PERMISSIONS: &[(&str, &str)] = &[
    ("workspace.manage", "Kelola profil dan pengaturan workspace"),
    ("members.manage", "Undang, ubah peran, dan hapus anggota tim"),
    ("accounts.write", "Buat, ubah, dan arsipkan akun keuangan"),
    ("transactions.create", "Buat dan edit draft transaksi"),
    ("transactions.post", "Posting transaksi ke buku besar"),
    ("transactions.reverse", "Balikkan (reverse) transaksi yang sudah diposting"),
    ("budgets.write", "Buat dan ubah anggaran"),
    ("reports.view", "Lihat laporan keuangan"),
    ("reports.export", "Ekspor laporan dan transaksi ke CSV"),
];

const SYSTEM_ROLES: &[RoleSeed] = &[
    RoleSeed {
        name: "owner",
        label: "Pemilik (Owner)",
        permissions: &[
            "workspace.manage",
            "members.manage",
            "accounts.write",
            "transactions.create",
            "transactions.post",
            "transactions.reverse",
            "budgets.write",
            "reports.view",
            "reports.export",
        ],
    },
    RoleSeed {
        name: "admin",
        label: "Admin",
        permissions: &[
            "workspace.manage",
            "members.manage",
            "accounts.write",
            "transactions.create",
            "transactions.post",
            "transactions.reverse",
            "budgets.write",
            "reports.view",
            "reports.export",
        ],
    },
    RoleSeed {
        name: "accountant",
        label: "Akuntan",
        permissions: &[
            "accounts.write",
            "transactions.create",
            "transactions.post",
            "transactions.reverse",
            "budgets.write",
            "reports.view",
            "reports.export",
        ],
    },
    RoleSeed {
        name: "staff",
        label: "Staf",
        permissions: &["transactions.create", "reports.view"],
    },
    RoleSeed {
        name: "viewer",
        label: "Peninjau (Viewer)",
        permissions: &["reports.view"],
    },
];

pub async fn ensure_system_rbac() -> laravel::Result<()> {
    let mut permission_ids = Vec::with_capacity(ALL_PERMISSIONS.len());
    for (key, description) in ALL_PERMISSIONS {
        let existing = Permission::query().filter(Permission::key.eq(*key)).first().await?;
        let perm = match existing {
            Some(p) => p,
            None => create!(Permission {
                key: (*key).to_string(),
                description: (*description).to_string(),
            })
            .await?,
        };
        permission_ids.push((*key, perm.id));
    }

    for seed in SYSTEM_ROLES {
        let existing_role = Role::query()
            .filter(Role::business_id.is_null())
            .filter(Role::name.eq(seed.name))
            .first()
            .await?;

        let role = match existing_role {
            Some(r) => r,
            None => create!(Role {
                business_id: None::<i64>,
                name: seed.name.to_string(),
                label: seed.label.to_string(),
                is_system: true,
            })
            .await?,
        };

        for perm_key in seed.permissions {
            if let Some((_, perm_id)) = permission_ids.iter().find(|(k, _)| k == perm_key) {
                let exists = RolePermission::query()
                    .filter(RolePermission::role_id.eq(role.id))
                    .filter(RolePermission::permission_id.eq(*perm_id))
                    .exists()
                    .await?;

                if !exists {
                    create!(RolePermission {
                        role_id: role.id,
                        permission_id: *perm_id,
                    })
                    .await?;
                }
            }
        }
    }

    Ok(())
}

pub async fn create_business_for_user(
    user: &User,
    name: String,
    business_type: String,
    industry: String,
    currency: String,
    timezone: String,
) -> laravel::Result<Business> {
    ensure_system_rbac().await?;

    let owner_role = Role::query()
        .filter(Role::business_id.is_null())
        .filter(Role::name.eq("owner"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("system owner role missing"))?;

    let slug = unique_slug(&name).await?;

    db::transaction(async |_| {
        let business = create!(Business {
            name,
            slug,
            business_type,
            industry,
            currency,
            timezone,
            owner_id: user.id,
        })
        .await?;

        create!(BusinessMember {
            business_id: business.id,
            user_id: Some(user.id),
            invited_email: None::<String>,
            role_id: owner_role.id,
            status: "active".to_string(),
            invitation_token: None::<String>,
            joined_at: Some(laravel::now()),
        })
        .await?;

        seed_default_accounting(&business).await?;

        Ok(business)
    })
    .await
}

async fn unique_slug(name: &str) -> laravel::Result<String> {
    let base: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    let base = if base.is_empty() { "bisnis".to_string() } else { base };
    let mut candidate = base.clone();
    let mut suffix = 1_u32;

    while Business::query().filter(Business::slug.eq(&candidate)).exists().await? {
        suffix += 1;
        candidate = format!("{base}-{suffix}");
    }

    Ok(candidate)
}

async fn seed_default_accounting(business: &Business) -> laravel::Result<()> {
    let coa_seeds = [
        ("1101", "Kas", "asset"),
        ("1102", "Bank", "asset"),
        ("1103", "Dompet Digital", "asset"),
        ("3101", "Modal & Saldo Awal", "equity"),
        ("4101", "Pendapatan Penjualan", "revenue"),
        ("4102", "Pendapatan Jasa", "revenue"),
        ("5101", "Beban Operasional", "expense"),
        ("5102", "Beban Gaji & Upah", "expense"),
        ("5103", "Beban Sewa & Utilitas", "expense"),
        ("5104", "Beban Pemasaran", "expense"),
    ];

    let mut coa_map = Vec::with_capacity(coa_seeds.len());
    for (code, name, classification) in coa_seeds {
        let coa = create!(ChartOfAccount {
            business_id: business.id,
            code: code.to_string(),
            name: name.to_string(),
            classification: classification.to_string(),
            is_system: true,
        })
        .await?;
        coa_map.push((code, coa.id));
    }

    let category_seeds = [
        ("Penjualan Produk", "income", "4101", "shopping-bag", "#047857"),
        ("Pendapatan Jasa", "income", "4102", "briefcase", "#047857"),
        ("Operasional", "expense", "5101", "receipt", "#B42318"),
        ("Gaji & Tim", "expense", "5102", "users", "#92400E"),
        ("Sewa & Utilitas", "expense", "5103", "building", "#53635A"),
        ("Pemasaran", "expense", "5104", "megaphone", "#047857"),
    ];

    for (name, kind, coa_code, icon, color) in category_seeds {
        if let Some((_, coa_id)) = coa_map.iter().find(|(c, _)| *c == coa_code) {
            create!(Category {
                business_id: business.id,
                chart_of_account_id: *coa_id,
                name: name.to_string(),
                kind: kind.to_string(),
                icon: Some(icon.to_string()),
                color: Some(color.to_string()),
                is_default: true,
            })
            .await?;
        }
    }

    Ok(())
}

pub async fn resolve_workspace_context(
    user: &User,
    session: Option<&Session>,
) -> laravel::Result<Option<WorkspaceContext>> {
    let memberships = BusinessMember::query()
        .filter(BusinessMember::user_id.eq(user.id))
        .filter(BusinessMember::status.eq("active"))
        .get()
        .await?;

    if memberships.is_empty() {
        return Ok(None);
    }

    let mut summaries = Vec::new();
    let mut role_ids = Vec::new();

    for member in memberships {
        let Some(business) = Business::query()
            .filter(Business::id.eq(member.business_id))
            .filter(Business::archived_at.is_null())
            .first()
            .await?
        else {
            continue;
        };

        let Some(role) = Role::find(member.role_id).await? else {
            continue;
        };

        role_ids.push((business.id, role.id));
        summaries.push(WorkspaceSummary {
            id: business.id,
            name: business.name,
            slug: business.slug,
            business_type: business.business_type,
            industry: business.industry,
            currency: business.currency,
            timezone: business.timezone,
            role_name: role.name,
            role_label: role.label,
        });
    }

    if summaries.is_empty() {
        return Ok(None);
    }

    let requested_id = session.and_then(|s| s.get::<i64>(ACTIVE_BUSINESS_SESSION_KEY));
    let active_business = requested_id
        .and_then(|id| summaries.iter().find(|b| b.id == id).cloned())
        .unwrap_or_else(|| summaries[0].clone());

    if let Some(s) = session
        && requested_id != Some(active_business.id)
    {
        s.put(ACTIVE_BUSINESS_SESSION_KEY, active_business.id);
    }

    let active_role_id = role_ids
        .iter()
        .find(|(bid, _)| *bid == active_business.id)
        .map(|(_, rid)| *rid)
        .unwrap_or(0);

    let role_perms = RolePermission::query()
        .filter(RolePermission::role_id.eq(active_role_id))
        .get()
        .await?;

    let mut permissions = Vec::with_capacity(role_perms.len());
    for rp in role_perms {
        if let Some(perm) = Permission::find(rp.permission_id).await? {
            permissions.push(perm.key);
        }
    }

    Ok(Some(WorkspaceContext {
        active_business,
        businesses: summaries,
        permissions,
    }))
}

pub async fn require_workspace_permission(
    user: &User,
    session: &Session,
    permission_key: &str,
) -> laravel::Result<WorkspaceContext> {
    let Some(ctx) = resolve_workspace_context(user, Some(session)).await? else {
        return Err(laravel::abort(403));
    };

    if !ctx.has_permission(permission_key) {
        return Err(laravel::abort(403));
    }

    Ok(ctx)
}
