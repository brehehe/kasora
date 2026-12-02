use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions::saas::{
    change_workspace_plan, ensure_default_plans, get_or_init_workspace_subscription,
};
use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePlanInput {
    #[validate(required)]
    plan_code: String,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let plans = ensure_default_plans().await?;
    let subscription = get_or_init_workspace_subscription(ctx.active_business.id).await?;

    Ok(inertia::render(
        "settings/Billing",
        props! {
            plans => plans,
            subscription => subscription,
        },
    )
    .into_response())
}

pub async fn change_plan(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<ChangePlanInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "workspace.manage").await?;
    change_workspace_plan(ctx.active_business.id, &form.plan_code, user.id).await?;

    Ok(Redirect::back().with("status", "Paket workspace berhasil diperbarui."))
}
