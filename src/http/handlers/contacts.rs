use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::{Contact, Transaction, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ContactInput {
    #[validate(required)]
    contact_type: String,
    #[validate(required, max_length(120))]
    name: String,
    #[validate(max_length(255))]
    email: Option<String>,
    #[validate(max_length(40))]
    phone: Option<String>,
    #[validate(max_length(120))]
    company: Option<String>,
    #[validate(max_length(500))]
    address: Option<String>,
    #[validate(max_length(1000))]
    notes: Option<String>,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let contacts = Contact::query()
        .filter(Contact::business_id.eq(ctx.active_business.id))
        .filter(Contact::archived_at.is_null())
        .order_by(Contact::name.asc())
        .get()
        .await?;

    Ok(inertia::render("contacts/Index", props! { contacts => contacts }).into_response())
}

pub async fn show(
    user: Authenticated<User>,
    session: Session,
    Params(contact_id): Params<i64>,
) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let contact = Contact::query()
        .filter(Contact::id.eq(contact_id))
        .filter(Contact::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let transactions = Transaction::query()
        .filter(Transaction::business_id.eq(ctx.active_business.id))
        .filter(Transaction::contact_id.eq(contact.id))
        .order_by(Transaction::transaction_date.desc())
        .limit(50)
        .get()
        .await?;

    Ok(inertia::render(
        "contacts/Show",
        props! {
            contact => contact,
            transactions => transactions,
        },
    )
    .into_response())
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<ContactInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.create").await?;

    if !matches!(form.contact_type.as_str(), "customer" | "supplier" | "other") {
        return Err(laravel::abort(422));
    }

    create!(Contact {
        business_id: ctx.active_business.id,
        contact_type: form.contact_type,
        name: form.name,
        email: form.email.filter(|s| !s.is_empty()),
        phone: form.phone.filter(|s| !s.is_empty()),
        company: form.company.filter(|s| !s.is_empty()),
        address: form.address.filter(|s| !s.is_empty()),
        notes: form.notes.filter(|s| !s.is_empty()),
    })
    .await?;

    Ok(Redirect::back().with("status", "Kontak berhasil ditambahkan."))
}

pub async fn destroy(
    user: Authenticated<User>,
    session: Session,
    Params(contact_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "accounts.write").await?;

    let mut contact = Contact::query()
        .filter(Contact::id.eq(contact_id))
        .filter(Contact::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let now = laravel::now();
    update!(contact { archived_at: Some(now) }).await?;

    Ok(Redirect::back().with("status", "Kontak berhasil diarsipkan."))
}
