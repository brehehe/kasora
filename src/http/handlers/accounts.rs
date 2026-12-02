use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::ledger::{NewAccountData, create_account_with_opening_balance};
use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::{Account, ChartOfAccount, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateAccountInput {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required)]
    account_type: String,
    chart_of_account_id: i64,
    #[validate(min_value(0))]
    opening_balance_minor: i64,
    opening_balance_date: Option<String>,
    #[validate(max_length(80))]
    account_number: Option<String>,
    #[validate(max_length(120))]
    institution_name: Option<String>,
    #[validate(max_length(500))]
    description: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAccountInput {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(max_length(80))]
    account_number: Option<String>,
    #[validate(max_length(120))]
    institution_name: Option<String>,
    #[validate(max_length(500))]
    description: Option<String>,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let accounts = Account::query()
        .filter(Account::business_id.eq(ctx.active_business.id))
        .order_by(Account::status.asc())
        .order_by(Account::name.asc())
        .get()
        .await?;

    let asset_coas = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(ctx.active_business.id))
        .filter(ChartOfAccount::classification.eq("asset"))
        .filter(ChartOfAccount::archived_at.is_null())
        .order_by(ChartOfAccount::code.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "accounts/Index",
        props! {
            accounts => accounts,
            asset_coas => asset_coas,
        },
    )
    .into_response())
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<CreateAccountInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "accounts.write").await?;

    let opening_date: Date = match form.opening_balance_date.as_deref() {
        Some(s) if !s.is_empty() => s.parse().map_err(|_| laravel::abort(422))?,
        _ => laravel::time::today(),
    };

    create_account_with_opening_balance(NewAccountData {
        business_id: ctx.active_business.id,
        chart_of_account_id: form.chart_of_account_id,
        name: form.name,
        account_type: form.account_type,
        currency: ctx.active_business.currency.clone(),
        opening_balance_minor: form.opening_balance_minor,
        opening_balance_date: opening_date,
        account_number: form.account_number.filter(|s| !s.is_empty()),
        institution_name: form.institution_name.filter(|s| !s.is_empty()),
        description: form.description.filter(|s| !s.is_empty()),
        actor_id: user.id,
    })
    .await?;

    Ok(Redirect::back().with("status", "Akun keuangan berhasil ditambahkan."))
}

pub async fn update(
    user: Authenticated<User>,
    session: Session,
    Params(account_id): Params<i64>,
    Valid(form): Valid<UpdateAccountInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "accounts.write").await?;

    let mut account = Account::query()
        .filter(Account::id.eq(account_id))
        .filter(Account::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    update!(account {
        name: form.name,
        account_number: form.account_number.filter(|s| !s.is_empty()),
        institution_name: form.institution_name.filter(|s| !s.is_empty()),
        description: form.description.filter(|s| !s.is_empty()),
    })
    .await?;

    Ok(Redirect::back().with("status", "Akun keuangan berhasil diperbarui."))
}

pub async fn destroy(
    user: Authenticated<User>,
    session: Session,
    Params(account_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "accounts.write").await?;

    let mut account = Account::query()
        .filter(Account::id.eq(account_id))
        .filter(Account::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let now = laravel::now();
    update!(account {
        status: "archived".to_string(),
        archived_at: Some(now),
    })
    .await?;

    Ok(Redirect::back().with("status", "Akun keuangan berhasil diarsipkan."))
}
