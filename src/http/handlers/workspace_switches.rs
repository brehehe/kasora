use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::workspaces::ACTIVE_BUSINESS_SESSION_KEY;
use crate::models::{Business, BusinessMember, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SwitchWorkspaceInput {
    business_id: i64,
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<SwitchWorkspaceInput>,
) -> laravel::Result<Redirect> {
    let is_member = BusinessMember::query()
        .filter(BusinessMember::business_id.eq(form.business_id))
        .filter(BusinessMember::user_id.eq(user.id))
        .filter(BusinessMember::status.eq("active"))
        .exists()
        .await?;

    let is_active_business = Business::query()
        .filter(Business::id.eq(form.business_id))
        .filter(Business::archived_at.is_null())
        .exists()
        .await?;

    if !is_member || !is_active_business {
        return Err(laravel::abort(403));
    }

    session.put(ACTIVE_BUSINESS_SESSION_KEY, form.business_id);

    Ok(Redirect::to("/dashboard").with("status", "Workspace aktif berhasil diganti."))
}
