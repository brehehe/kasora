use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::ledger::post_transaction;
use crate::actions::workspaces::require_workspace_permission;
use crate::models::User;

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Params(transaction_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.post").await?;
    post_transaction(ctx.active_business.id, transaction_id, user.id).await?;

    Ok(Redirect::back().with("status", "Transaksi berhasil diposting ke buku besar."))
}
