use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::workspaces::{
    ensure_system_rbac, require_workspace_permission, resolve_workspace_context,
};
use crate::models::{Business, BusinessMember, Role, User};

#[derive(Clone, Debug, Serialize)]
pub struct MemberRow {
    pub id: i64,
    pub user_id: Option<i64>,
    pub name: String,
    pub email: String,
    pub role_id: i64,
    pub role_name: String,
    pub role_label: String,
    pub status: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfileInput {
    #[validate(required, max_length(120))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePasswordInput {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateBusinessInput {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, max_length(60))]
    business_type: String,
    #[validate(required, max_length(80))]
    industry: String,
    #[validate(required, max_length(64))]
    timezone: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct InviteMemberInput {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    role_name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMemberRoleInput {
    role_name: String,
}

pub async fn profile() -> Page {
    inertia::render("settings/Profile", props! {})
}

pub async fn update_profile(
    Authenticated(mut model): Authenticated<User>,
    Valid(form): Valid<UpdateProfileInput>,
) -> laravel::Result<Redirect> {
    update!(model { name: form.name }).await?;

    Ok(Redirect::back().with("status", "Profil berhasil diperbarui."))
}

pub async fn update_password(
    auth: Auth<User>,
    Valid(form): Valid<UpdatePasswordInput>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "Kata sandi berhasil diperbarui."))
}

pub async fn business(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(_) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    Ok(inertia::render("settings/Business", props! {}).into_response())
}

pub async fn update_business(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<UpdateBusinessInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "workspace.manage").await?;
    let mut business = Business::find_or_fail(ctx.active_business.id).await?;

    update!(business {
        name: form.name,
        business_type: form.business_type,
        industry: form.industry,
        timezone: form.timezone,
    })
    .await?;

    Ok(Redirect::back().with("status", "Profil bisnis berhasil diperbarui."))
}

pub async fn team(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    ensure_system_rbac().await?;

    let roles = Role::query().filter(Role::business_id.is_null()).get().await?;
    let raw_members = BusinessMember::query()
        .filter(BusinessMember::business_id.eq(ctx.active_business.id))
        .get()
        .await?;

    let mut members = Vec::with_capacity(raw_members.len());
    for member in raw_members {
        let role = roles.iter().find(|r| r.id == member.role_id);
        let (name, email) = match member.user_id {
            Some(uid) => match User::find(uid).await? {
                Some(u) => (u.name, u.email),
                None => ("Pengguna".to_string(), member.invited_email.unwrap_or_default()),
            },
            None => (
                "Menunggu Bergabung".to_string(),
                member.invited_email.unwrap_or_default(),
            ),
        };

        members.push(MemberRow {
            id: member.id,
            user_id: member.user_id,
            name,
            email,
            role_id: member.role_id,
            role_name: role.map(|r| r.name.clone()).unwrap_or_default(),
            role_label: role.map(|r| r.label.clone()).unwrap_or_default(),
            status: member.status,
        });
    }

    Ok(inertia::render(
        "settings/Team",
        props! {
            members => members,
            roles => roles,
        },
    )
    .into_response())
}

pub async fn invite_member(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<InviteMemberInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "members.manage").await?;
    ensure_system_rbac().await?;

    let Some(role) = Role::query()
        .filter(Role::business_id.is_null())
        .filter(Role::name.eq(&form.role_name))
        .first()
        .await?
    else {
        invalid!(role_name => "Peran tidak valid.");
    };

    let existing_user = User::query().filter(User::email.eq(&form.email)).first().await?;

    if let Some(target_user) = existing_user {
        let already_member = BusinessMember::query()
            .filter(BusinessMember::business_id.eq(ctx.active_business.id))
            .filter(BusinessMember::user_id.eq(target_user.id))
            .exists()
            .await?;

        if already_member {
            invalid!(email => "Pengguna ini sudah terdaftar di workspace.");
        }

        create!(BusinessMember {
            business_id: ctx.active_business.id,
            user_id: Some(target_user.id),
            invited_email: Some(form.email),
            role_id: role.id,
            status: "active".to_string(),
            invitation_token: None::<String>,
            joined_at: Some(laravel::now()),
        })
        .await?;

        return Ok(Redirect::back().with("status", "Anggota tim berhasil ditambahkan ke workspace."));
    }

    let already_invited = BusinessMember::query()
        .filter(BusinessMember::business_id.eq(ctx.active_business.id))
        .filter(BusinessMember::invited_email.eq(&form.email))
        .exists()
        .await?;

    if already_invited {
        invalid!(email => "Email ini sudah memiliki undangan aktif.");
    }

    create!(BusinessMember {
        business_id: ctx.active_business.id,
        user_id: None::<i64>,
        invited_email: Some(form.email),
        role_id: role.id,
        status: "invited".to_string(),
        invitation_token: Some(format!("inv_{}", laravel::now().timestamp())),
        joined_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    Ok(Redirect::back().with("status", "Undangan anggota tim berhasil dibuat."))
}

pub async fn update_member_role(
    user: Authenticated<User>,
    session: Session,
    Params(member_id): Params<i64>,
    Valid(form): Valid<UpdateMemberRoleInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "members.manage").await?;
    ensure_system_rbac().await?;

    let mut member = BusinessMember::query()
        .filter(BusinessMember::id.eq(member_id))
        .filter(BusinessMember::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let Some(new_role) = Role::query()
        .filter(Role::business_id.is_null())
        .filter(Role::name.eq(&form.role_name))
        .first()
        .await?
    else {
        invalid!(role_name => "Peran tidak valid.");
    };

    let owner_role = Role::query()
        .filter(Role::business_id.is_null())
        .filter(Role::name.eq("owner"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("system owner role missing"))?;

    if member.role_id == owner_role.id && new_role.id != owner_role.id {
        let owner_count = BusinessMember::query()
            .filter(BusinessMember::business_id.eq(ctx.active_business.id))
            .filter(BusinessMember::role_id.eq(owner_role.id))
            .filter(BusinessMember::status.eq("active"))
            .count()
            .await?;

        if owner_count <= 1 {
            return Ok(Redirect::back().with(
                "error",
                "Pemilik terakhir tidak dapat diturunkan tanpa mentransfer kepemilikan terlebih dahulu.",
            ));
        }
    }

    update!(member { role_id: new_role.id }).await?;

    Ok(Redirect::back().with("status", "Peran anggota berhasil diperbarui."))
}

pub async fn remove_member(
    user: Authenticated<User>,
    session: Session,
    Params(member_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "members.manage").await?;

    let member = BusinessMember::query()
        .filter(BusinessMember::id.eq(member_id))
        .filter(BusinessMember::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let owner_role = Role::query()
        .filter(Role::business_id.is_null())
        .filter(Role::name.eq("owner"))
        .first()
        .await?;

    if let Some(owner) = owner_role
        && member.role_id == owner.id
    {
        let owner_count = BusinessMember::query()
            .filter(BusinessMember::business_id.eq(ctx.active_business.id))
            .filter(BusinessMember::role_id.eq(owner.id))
            .filter(BusinessMember::status.eq("active"))
            .count()
            .await?;

        if owner_count <= 1 {
            return Ok(Redirect::back().with(
                "error",
                "Pemilik terakhir workspace tidak dapat dihapus.",
            ));
        }
    }

    member.delete().await?;

    Ok(Redirect::back().with("status", "Anggota berhasil dihapus dari workspace."))
}
