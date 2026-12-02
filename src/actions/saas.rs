use laravel::model::{create, update};
use laravel::time::{ToSpan, civil::Date};
use serde::Serialize;

use crate::actions::ledger::record_audit;
use crate::actions::reports::build_budgets_summary;
use crate::models::{
    Account, BankStatementLine, Bill, Invoice, SubscriptionPlan, Transaction, WorkspaceSubscription,
};

#[derive(Clone, Debug, Serialize)]
pub struct InsightItem {
    pub severity: String,
    pub title: String,
    pub detail: String,
    pub action_href: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AdvancedAnalyticsPayload {
    pub liquid_balance_minor: i64,
    pub total_inflow_minor: i64,
    pub total_outflow_minor: i64,
    pub avg_monthly_burn_minor: i64,
    pub runway_months: Option<i64>,
    pub ar_outstanding_minor: i64,
    pub ap_outstanding_minor: i64,
    pub insights: Vec<InsightItem>,
}

pub async fn ensure_default_plans() -> laravel::Result<Vec<SubscriptionPlan>> {
    let specs = [
        (
            "starter",
            "Starter (Gratis)",
            0_i64,
            3_i32,
            3_i32,
            r#"["Pencatatan kas & bank","Laporan arus kas dasar","Maksimal 3 anggota tim"]"#,
        ),
        (
            "growth",
            "Growth",
            199_000_i64,
            10_i32,
            15_i32,
            r#"["Faktur (AR) & Tagihan (AP)","Anggaran & transaksi berulang","Laporan akuntansi formal"]"#,
        ),
        (
            "scale",
            "Scale",
            499_000_i64,
            50_i32,
            100_i32,
            r#"["Anggota & akun hampir tanpa batas","Rekonsiliasi mutasi bank","Analitik & insights lanjutan"]"#,
        ),
    ];

    for (code, name, price, max_m, max_a, features) in specs {
        let exists = SubscriptionPlan::query()
            .filter(SubscriptionPlan::code.eq(code))
            .exists()
            .await?;
        if !exists {
            create!(SubscriptionPlan {
                code: code.to_string(),
                name: name.to_string(),
                monthly_price_minor: price,
                max_members: max_m,
                max_accounts: max_a,
                features_json: features.to_string(),
                is_active: true,
            })
            .await?;
        }
    }

    SubscriptionPlan::query()
        .filter(SubscriptionPlan::is_active.eq(true))
        .order_by(SubscriptionPlan::monthly_price_minor.asc())
        .get()
        .await
}

pub async fn get_or_init_workspace_subscription(
    business_id: i64,
) -> laravel::Result<WorkspaceSubscription> {
    let plans = ensure_default_plans().await?;
    if let Some(sub) = WorkspaceSubscription::query()
        .filter(WorkspaceSubscription::business_id.eq(business_id))
        .first()
        .await?
    {
        return Ok(sub);
    }

    let starter = plans
        .into_iter()
        .find(|p| p.code == "starter")
        .ok_or_else(|| laravel::Error::msg("starter plan missing"))?;

    let today = laravel::time::today();
    let end = today.checked_add(1.month()).unwrap_or(today);

    create!(WorkspaceSubscription {
        business_id,
        plan_id: starter.id,
        status: "active".to_string(),
        billing_cycle: "monthly".to_string(),
        current_period_start: today,
        current_period_end: end,
        payment_provider: None::<String>,
    })
    .await
}

pub async fn change_workspace_plan(
    business_id: i64,
    plan_code: &str,
    actor_id: i64,
) -> laravel::Result<WorkspaceSubscription> {
    let _ = ensure_default_plans().await?;
    let plan = SubscriptionPlan::query()
        .filter(SubscriptionPlan::code.eq(plan_code))
        .filter(SubscriptionPlan::is_active.eq(true))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(422))?;

    let mut sub = get_or_init_workspace_subscription(business_id).await?;
    update!(sub { plan_id: plan.id }).await?;

    record_audit(
        business_id,
        Some(actor_id),
        "subscription.plan_changed",
        "workspace_subscription",
        sub.id,
        serde_json::json!({ "plan_code": plan.code, "plan_name": plan.name }),
    )
    .await?;

    Ok(sub)
}

pub async fn import_bank_statement_csv(
    business_id: i64,
    account_id: i64,
    csv_content: &str,
    actor_id: i64,
) -> laravel::Result<usize> {
    let account_ok = Account::query()
        .filter(Account::id.eq(account_id))
        .filter(Account::business_id.eq(business_id))
        .exists()
        .await?;
    if !account_ok {
        return Err(laravel::abort(422));
    }

    let mut imported = 0_usize;
    for raw_line in csv_content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.to_lowercase().starts_with("date,") {
            continue;
        }
        let parts: Vec<&str> = line.splitn(3, ',').collect();
        if parts.len() < 3 {
            continue;
        }
        let Ok(stmt_date) = parts[0].trim().parse::<Date>() else {
            continue;
        };
        let description = parts[1].trim().trim_matches('"').to_string();
        let Ok(amount_minor) = parts[2].trim().parse::<i64>() else {
            continue;
        };
        if amount_minor == 0 || description.is_empty() {
            continue;
        }

        create!(BankStatementLine {
            business_id,
            account_id,
            statement_date: stmt_date,
            description,
            amount_minor,
            reference: None::<String>,
            matched_transaction_id: None::<i64>,
            status: "unmatched".to_string(),
            imported_by: actor_id,
        })
        .await?;
        imported += 1;
    }

    Ok(imported)
}

pub async fn auto_match_bank_statements(
    business_id: i64,
    account_id: i64,
) -> laravel::Result<usize> {
    let unmatched = BankStatementLine::query()
        .filter(BankStatementLine::business_id.eq(business_id))
        .filter(BankStatementLine::account_id.eq(account_id))
        .filter(BankStatementLine::status.eq("unmatched"))
        .get()
        .await?;

    let posted_txs = Transaction::query()
        .filter(Transaction::business_id.eq(business_id))
        .filter(Transaction::account_id.eq(account_id))
        .filter(Transaction::status.eq("posted"))
        .get()
        .await?;

    let mut matched_count = 0_usize;
    for mut line in unmatched {
        let found = posted_txs.iter().find(|t| {
            let signed_tx = match t.transaction_type.as_str() {
                "income" => t.amount_minor,
                "expense" | "transfer" => -t.amount_minor,
                _ => 0,
            };
            let days_diff = line
                .statement_date
                .until(t.transaction_date)
                .map(|s| s.get_days().abs())
                .unwrap_or(99);
            signed_tx == line.amount_minor && days_diff <= 3
        });

        if let Some(tx) = found {
            update!(line {
                matched_transaction_id: Some(tx.id),
                status: "matched".to_string(),
            })
            .await?;
            matched_count += 1;
        }
    }

    Ok(matched_count)
}

pub async fn build_advanced_analytics_and_insights(
    business_id: i64,
) -> laravel::Result<AdvancedAnalyticsPayload> {
    let accounts = Account::query()
        .filter(Account::business_id.eq(business_id))
        .filter(Account::status.eq("active"))
        .get()
        .await?;
    let liquid_balance_minor: i64 = accounts.iter().map(|a| a.current_balance_minor).sum();

    let posted = Transaction::query()
        .filter(Transaction::business_id.eq(business_id))
        .filter(Transaction::status.eq("posted"))
        .get()
        .await?;

    let mut total_inflow_minor = 0_i64;
    let mut total_outflow_minor = 0_i64;
    let mut months = std::collections::BTreeSet::new();

    for t in &posted {
        months.insert(t.transaction_date.to_string()[..7].to_string());
        if t.transaction_type == "income" {
            total_inflow_minor += t.amount_minor;
        } else if t.transaction_type == "expense" {
            total_outflow_minor += t.amount_minor;
        }
    }

    let month_count = (months.len() as i64).max(1);
    let avg_monthly_burn_minor = total_outflow_minor / month_count;
    let runway_months = if avg_monthly_burn_minor > 0 {
        Some(liquid_balance_minor.max(0) / avg_monthly_burn_minor)
    } else {
        None
    };

    let invoices = Invoice::query()
        .filter(Invoice::business_id.eq(business_id))
        .get()
        .await?;
    let ar_outstanding_minor: i64 = invoices
        .iter()
        .filter(|i| i.status != "void" && i.status != "paid")
        .map(|i| (i.total_minor - i.paid_minor).max(0))
        .sum();

    let bills = Bill::query()
        .filter(Bill::business_id.eq(business_id))
        .get()
        .await?;
    let ap_outstanding_minor: i64 = bills
        .iter()
        .filter(|b| b.status != "void" && b.status != "paid")
        .map(|b| (b.total_minor - b.paid_minor).max(0))
        .sum();

    let mut insights = Vec::new();

    if let Some(runway) = runway_months
        && runway < 3
    {
        insights.push(InsightItem {
            severity: "critical".to_string(),
            title: "Ketahanan Kas (Runway) di Bawah 3 Bulan".to_string(),
            detail: format!(
                "Berdasarkan rata-rata pengeluaran bulanan, saldo likuid saat ini cukup untuk sekitar {runway} bulan."
            ),
            action_href: "/reports".to_string(),
        });
    }

    if ar_outstanding_minor > 0 {
        insights.push(InsightItem {
            severity: "info".to_string(),
            title: "Piutang Pelanggan Belum Tertagih".to_string(),
            detail: "Terdapat faktur penjualan yang masih menunggu pelunasan dari pelanggan.".to_string(),
            action_href: "/invoices".to_string(),
        });
    }

    if ap_outstanding_minor > 0 {
        insights.push(InsightItem {
            severity: "warning".to_string(),
            title: "Tagihan Pemasok Menunggu Pembayaran".to_string(),
            detail: "Pastikan jadwal pembayaran tagihan pemasok sesuai dengan ketersediaan kas.".to_string(),
            action_href: "/bills".to_string(),
        });
    }

    let budgets = build_budgets_summary(business_id).await?;
    for b in budgets {
        if b.alert_level == "exceeded" || b.alert_level == "warning" {
            insights.push(InsightItem {
                severity: if b.alert_level == "exceeded" { "critical" } else { "warning" }.to_string(),
                title: format!("Anggaran \"{}\" mencapai {}%", b.name, b.utilization_pct),
                detail: "Realisasi belanja pada periode anggaran ini memerlukan perhatian.".to_string(),
                action_href: "/budgets".to_string(),
            });
        }
    }

    if insights.is_empty() {
        insights.push(InsightItem {
            severity: "info".to_string(),
            title: "Kondisi Operasional Terpantau Stabil".to_string(),
            detail: "Tidak ada peringatan anggaran atau runway kritis berdasarkan data buku besar saat ini.".to_string(),
            action_href: "/dashboard".to_string(),
        });
    }

    Ok(AdvancedAnalyticsPayload {
        liquid_balance_minor,
        total_inflow_minor,
        total_outflow_minor,
        avg_monthly_burn_minor,
        runway_months,
        ar_outstanding_minor,
        ap_outstanding_minor,
        insights,
    })
}
