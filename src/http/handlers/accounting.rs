use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::expansion::{build_formal_accounting_reports, close_accounting_period};
use crate::actions::workspaces::require_workspace_permission;
use crate::models::{AccountingPeriod, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ClosePeriodInput {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required)]
    start_date: String,
    #[validate(required)]
    end_date: String,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let ctx = require_workspace_permission(&user, &session, "reports.view").await?;

    let accounting = build_formal_accounting_reports(ctx.active_business.id).await?;
    let periods = AccountingPeriod::query()
        .filter(AccountingPeriod::business_id.eq(ctx.active_business.id))
        .order_by(AccountingPeriod::start_date.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "accounting/Index",
        props! {
            accounting => accounting,
            periods => periods,
        },
    )
    .into_response())
}

pub async fn close_period(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<ClosePeriodInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "workspace.manage").await?;
    let start_date: Date = form.start_date.parse().map_err(|_| laravel::abort(422))?;
    let end_date: Date = form.end_date.parse().map_err(|_| laravel::abort(422))?;

    close_accounting_period(
        ctx.active_business.id,
        form.name,
        start_date,
        end_date,
        user.id,
    )
    .await?;

    Ok(Redirect::back().with("status", "Periode akuntansi berhasil ditutup."))
}
