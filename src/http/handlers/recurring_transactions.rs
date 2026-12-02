use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::expansion::run_recurring_transaction;
use crate::actions::ledger::validate_transaction_relations;
use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::{Account, Category, RecurringTransaction, User};

#[derive(Clone, Debug, Serialize)]
pub struct RecurringRow {
    pub id: i64,
    pub transaction_type: String,
    pub account_name: String,
    pub category_name: Option<String>,
    pub amount_minor: i64,
    pub description: String,
    pub frequency: String,
    pub next_run_date: String,
    pub status: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateRecurringInput {
    #[validate(required)]
    transaction_type: String,
    account_id: i64,
    destination_account_id: Option<i64>,
    category_id: Option<i64>,
    #[validate(min_value(1))]
    amount_minor: i64,
    #[validate(required, max_length(255))]
    description: String,
    #[validate(required)]
    frequency: String,
    #[validate(required)]
    next_run_date: String,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let biz_id = ctx.active_business.id;
    let raw = RecurringTransaction::query()
        .filter(RecurringTransaction::business_id.eq(biz_id))
        .order_by(RecurringTransaction::next_run_date.asc())
        .get()
        .await?;

    let accounts = Account::query()
        .filter(Account::business_id.eq(biz_id))
        .filter(Account::status.eq("active"))
        .get()
        .await?;

    let categories = Category::query()
        .filter(Category::business_id.eq(biz_id))
        .filter(Category::archived_at.is_null())
        .get()
        .await?;

    let items: Vec<RecurringRow> = raw
        .into_iter()
        .map(|r| RecurringRow {
            id: r.id,
            transaction_type: r.transaction_type,
            account_name: accounts
                .iter()
                .find(|a| a.id == r.account_id)
                .map(|a| a.name.clone())
                .unwrap_or_default(),
            category_name: r
                .category_id
                .and_then(|cid| categories.iter().find(|c| c.id == cid).map(|c| c.name.clone())),
            amount_minor: r.amount_minor,
            description: r.description,
            frequency: r.frequency,
            next_run_date: r.next_run_date.to_string(),
            status: r.status,
        })
        .collect();

    Ok(inertia::render(
        "recurring/Index",
        props! {
            items => items,
            accounts => accounts,
            categories => categories,
        },
    )
    .into_response())
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<CreateRecurringInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.create").await?;

    let next_run_date: Date = form.next_run_date.parse().map_err(|_| laravel::abort(422))?;
    validate_transaction_relations(
        ctx.active_business.id,
        &form.transaction_type,
        form.account_id,
        form.destination_account_id,
        form.category_id,
        None,
    )
    .await?;

    create!(RecurringTransaction {
        business_id: ctx.active_business.id,
        transaction_type: form.transaction_type,
        account_id: form.account_id,
        destination_account_id: form.destination_account_id,
        category_id: form.category_id,
        contact_id: None::<i64>,
        amount_minor: form.amount_minor,
        description: form.description,
        frequency: form.frequency,
        next_run_date,
        status: "active".to_string(),
        created_by: user.id,
    })
    .await?;

    Ok(Redirect::back().with("status", "Jadwal transaksi berulang berhasil dibuat."))
}

pub async fn run_now(
    user: Authenticated<User>,
    session: Session,
    Params(recurring_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.post").await?;
    run_recurring_transaction(
        ctx.active_business.id,
        recurring_id,
        ctx.active_business.currency.clone(),
        user.id,
    )
    .await?;

    Ok(Redirect::back().with("status", "Transaksi berulang berhasil dijalankan dan diposting."))
}

pub async fn toggle(
    user: Authenticated<User>,
    session: Session,
    Params(recurring_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.create").await?;

    let mut rec = RecurringTransaction::query()
        .filter(RecurringTransaction::id.eq(recurring_id))
        .filter(RecurringTransaction::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let next_status = if rec.status == "active" { "paused" } else { "active" };
    update!(rec { status: next_status.to_string() }).await?;

    Ok(Redirect::back().with("status", "Status transaksi berulang diperbarui."))
}
