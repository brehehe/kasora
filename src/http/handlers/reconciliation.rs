use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions::saas::{auto_match_bank_statements, import_bank_statement_csv};
use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::{Account, BankStatementLine, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ImportStatementInput {
    account_id: i64,
    #[validate(required)]
    csv_content: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AutoMatchInput {
    account_id: i64,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let accounts = Account::query()
        .filter(Account::business_id.eq(ctx.active_business.id))
        .filter(Account::status.eq("active"))
        .order_by(Account::name.asc())
        .get()
        .await?;

    let statements = BankStatementLine::query()
        .filter(BankStatementLine::business_id.eq(ctx.active_business.id))
        .order_by(BankStatementLine::statement_date.desc())
        .order_by(BankStatementLine::id.desc())
        .limit(100)
        .get()
        .await?;

    Ok(inertia::render(
        "reconciliation/Index",
        props! {
            accounts => accounts,
            statements => statements,
        },
    )
    .into_response())
}

pub async fn import_csv(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<ImportStatementInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "accounts.write").await?;
    let count = import_bank_statement_csv(
        ctx.active_business.id,
        form.account_id,
        &form.csv_content,
        user.id,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("{count} baris mutasi bank berhasil diimpor."),
    ))
}

pub async fn auto_match(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<AutoMatchInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "accounts.write").await?;
    let matched = auto_match_bank_statements(ctx.active_business.id, form.account_id).await?;

    Ok(Redirect::back().with(
        "status",
        format!("{matched} mutasi bank berhasil dicocokkan dengan buku besar."),
    ))
}
