use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::expansion::{LineItemInput, create_invoice_with_items, record_invoice_payment};
use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::{Account, Category, Contact, Invoice, User};

#[derive(Clone, Debug, Serialize)]
pub struct InvoiceRow {
    pub id: i64,
    pub invoice_number: String,
    pub contact_name: String,
    pub issue_date: String,
    pub due_date: String,
    pub status: String,
    pub currency: String,
    pub total_minor: i64,
    pub paid_minor: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateInvoiceInput {
    contact_id: i64,
    #[validate(required)]
    issue_date: String,
    #[validate(required)]
    due_date: String,
    #[validate(required, max_length(255))]
    description: String,
    category_id: Option<i64>,
    #[validate(min_value(1))]
    quantity: i64,
    #[validate(min_value(1))]
    unit_price_minor: i64,
    notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PayInvoiceInput {
    account_id: i64,
    #[validate(min_value(1))]
    amount_minor: i64,
    #[validate(required)]
    payment_date: String,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let biz_id = ctx.active_business.id;
    let raw_invoices = Invoice::query()
        .filter(Invoice::business_id.eq(biz_id))
        .order_by(Invoice::issue_date.desc())
        .order_by(Invoice::id.desc())
        .get()
        .await?;

    let contacts = Contact::query()
        .filter(Contact::business_id.eq(biz_id))
        .filter(Contact::archived_at.is_null())
        .order_by(Contact::name.asc())
        .get()
        .await?;

    let accounts = Account::query()
        .filter(Account::business_id.eq(biz_id))
        .filter(Account::status.eq("active"))
        .order_by(Account::name.asc())
        .get()
        .await?;

    let income_categories = Category::query()
        .filter(Category::business_id.eq(biz_id))
        .filter(Category::kind.eq("income"))
        .filter(Category::archived_at.is_null())
        .get()
        .await?;

    let invoices: Vec<InvoiceRow> = raw_invoices
        .into_iter()
        .map(|inv| {
            let contact_name = contacts
                .iter()
                .find(|c| c.id == inv.contact_id)
                .map(|c| c.name.clone())
                .unwrap_or_default();
            InvoiceRow {
                id: inv.id,
                invoice_number: inv.invoice_number,
                contact_name,
                issue_date: inv.issue_date.to_string(),
                due_date: inv.due_date.to_string(),
                status: inv.status,
                currency: inv.currency,
                total_minor: inv.total_minor,
                paid_minor: inv.paid_minor,
            }
        })
        .collect();

    Ok(inertia::render(
        "invoices/Index",
        props! {
            invoices => invoices,
            contacts => contacts,
            accounts => accounts,
            income_categories => income_categories,
        },
    )
    .into_response())
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<CreateInvoiceInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.create").await?;

    let issue_date: Date = form.issue_date.parse().map_err(|_| laravel::abort(422))?;
    let due_date: Date = form.due_date.parse().map_err(|_| laravel::abort(422))?;

    create_invoice_with_items(
        ctx.active_business.id,
        form.contact_id,
        issue_date,
        due_date,
        ctx.active_business.currency.clone(),
        form.notes.filter(|s| !s.is_empty()),
        vec![LineItemInput {
            category_id: form.category_id,
            description: form.description,
            quantity: form.quantity,
            unit_price_minor: form.unit_price_minor,
        }],
        user.id,
    )
    .await?;

    Ok(Redirect::back().with("status", "Faktur penjualan berhasil dibuat."))
}

pub async fn pay(
    user: Authenticated<User>,
    session: Session,
    Params(invoice_id): Params<i64>,
    Valid(form): Valid<PayInvoiceInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.post").await?;
    let payment_date: Date = form.payment_date.parse().map_err(|_| laravel::abort(422))?;

    record_invoice_payment(
        ctx.active_business.id,
        invoice_id,
        form.account_id,
        form.amount_minor,
        payment_date,
        user.id,
    )
    .await?;

    Ok(Redirect::back().with("status", "Pembayaran faktur berhasil dicatat dan diposting."))
}
