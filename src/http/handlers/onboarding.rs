use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions::workspaces::{
    ACTIVE_BUSINESS_SESSION_KEY, create_business_for_user, resolve_workspace_context,
};
use crate::models::User;

#[laravel::query]
pub struct OnboardingQuery {
    #[serde(default)]
    pub new: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateBusinessInput {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, max_length(60))]
    business_type: String,
    #[validate(required, max_length(80))]
    industry: String,
    #[validate(required, min_length(3), max_length(3))]
    currency: String,
    #[validate(required, max_length(64))]
    timezone: String,
}

pub async fn show(
    user: Authenticated<User>,
    session: Session,
    Query(query): Query<OnboardingQuery>,
) -> laravel::Result<Response> {
    let existing = resolve_workspace_context(&user, Some(&session)).await?;
    if existing.is_some() && !query.new {
        return Ok(Redirect::to("/dashboard").into_response());
    }

    Ok(inertia::render(
        "onboarding/BusinessSetup",
        props! {
            has_existing_workspace => existing.is_some(),
        },
    )
    .into_response())
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<CreateBusinessInput>,
) -> laravel::Result<Redirect> {
    let business = create_business_for_user(
        &user,
        form.name,
        form.business_type,
        form.industry,
        form.currency.to_uppercase(),
        form.timezone,
    )
    .await?;

    session.put(ACTIVE_BUSINESS_SESSION_KEY, business.id);

    Ok(Redirect::to("/dashboard").with("status", "Workspace bisnis berhasil dibuat."))
}
