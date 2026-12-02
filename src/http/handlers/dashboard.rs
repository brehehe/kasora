use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::reports::build_dashboard_and_report_data;
use crate::actions::workspaces::resolve_workspace_context;
use crate::models::User;

#[laravel::query]
pub struct DashboardQuery {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn show(
    user: Authenticated<User>,
    session: Session,
    Query(query): Query<DashboardQuery>,
) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let start_date: Option<Date> = query
        .start_date
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse().ok());
    let end_date: Option<Date> = query
        .end_date
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse().ok());

    let dashboard = build_dashboard_and_report_data(
        ctx.active_business.id,
        start_date,
        end_date,
        None,
        None,
    )
    .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            dashboard => dashboard,
            filters => props! {
                start_date => query.start_date.unwrap_or_default(),
                end_date => query.end_date.unwrap_or_default(),
            },
        },
    )
    .into_response())
}
