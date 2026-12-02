use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions::saas::build_advanced_analytics_and_insights;
use crate::actions::workspaces::require_workspace_permission;
use crate::models::User;

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let ctx = require_workspace_permission(&user, &session, "reports.view").await?;
    let analytics = build_advanced_analytics_and_insights(ctx.active_business.id).await?;

    Ok(inertia::render(
        "insights/Index",
        props! {
            analytics => analytics,
        },
    )
    .into_response())
}
