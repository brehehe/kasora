use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::reports::build_dashboard_and_report_data;
use crate::actions::workspaces::require_workspace_permission;
use crate::models::{Account, Category, User};

#[laravel::query]
pub struct ReportFilters {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub account_id: Option<i64>,
    pub category_id: Option<i64>,
}

pub async fn index(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Response> {
    let ctx = require_workspace_permission(&user, &session, "reports.view").await?;

    let start_date: Option<Date> = filters
        .start_date
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse().ok());
    let end_date: Option<Date> = filters
        .end_date
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse().ok());

    let report = build_dashboard_and_report_data(
        ctx.active_business.id,
        start_date,
        end_date,
        filters.account_id,
        filters.category_id,
    )
    .await?;

    let accounts = Account::query()
        .filter(Account::business_id.eq(ctx.active_business.id))
        .filter(Account::status.eq("active"))
        .order_by(Account::name.asc())
        .get()
        .await?;

    let categories = Category::query()
        .filter(Category::business_id.eq(ctx.active_business.id))
        .filter(Category::archived_at.is_null())
        .order_by(Category::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "reports/Index",
        props! {
            report => report,
            accounts => accounts,
            categories => categories,
            filters => props! {
                start_date => filters.start_date.unwrap_or_default(),
                end_date => filters.end_date.unwrap_or_default(),
                account_id => filters.account_id,
                category_id => filters.category_id,
            },
        },
    )
    .into_response())
}

pub async fn export(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Response> {
    let ctx = require_workspace_permission(&user, &session, "reports.export").await?;

    let start_date: Option<Date> = filters
        .start_date
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse().ok());
    let end_date: Option<Date> = filters
        .end_date
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse().ok());

    let report = build_dashboard_and_report_data(
        ctx.active_business.id,
        start_date,
        end_date,
        filters.account_id,
        filters.category_id,
    )
    .await?;

    let mut csv = String::from("Bagian,Nama,Nominal,Mata Uang\n");
    csv.push_str(&format!(
        "Ringkasan Arus Kas,Total Saldo Likuid,{},{}\n",
        report.total_liquid_balance_minor, ctx.active_business.currency
    ));
    csv.push_str(&format!(
        "Ringkasan Arus Kas,Total Arus Masuk,{},{}\n",
        report.total_inflow_minor, ctx.active_business.currency
    ));
    csv.push_str(&format!(
        "Ringkasan Arus Kas,Total Arus Keluar,{},{}\n",
        report.total_outflow_minor, ctx.active_business.currency
    ));
    csv.push_str(&format!(
        "Ringkasan Arus Kas,Arus Kas Bersih,{},{}\n",
        report.net_cash_flow_minor, ctx.active_business.currency
    ));

    for row in report.income_breakdown {
        csv.push_str(&format!(
            "Pemasukan per Kategori,\"{}\",{},{}\n",
            row.category_name.replace('"', "\"\""),
            row.total_minor,
            ctx.active_business.currency
        ));
    }
    for row in report.expense_breakdown {
        csv.push_str(&format!(
            "Pengeluaran per Kategori,\"{}\",{},{}\n",
            row.category_name.replace('"', "\"\""),
            row.total_minor,
            ctx.active_business.currency
        ));
    }

    Ok(Response::new(csv)
        .with_header("content-type", "text/csv; charset=utf-8")
        .with_header(
            "content-disposition",
            "attachment; filename=\"kasora-laporan.csv\"",
        ))
}
