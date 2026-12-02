use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::ledger::{post_transaction, record_audit};
use crate::actions::workspaces::require_workspace_permission;
use crate::models::{Transaction, User};

pub async fn submit(
    user: Authenticated<User>,
    session: Session,
    Params(transaction_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.create").await?;

    let mut tx_record = Transaction::query()
        .filter(Transaction::id.eq(transaction_id))
        .filter(Transaction::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if tx_record.status != "draft" {
        return Err(laravel::abort(422));
    }

    update!(tx_record {
        status: "pending_approval".to_string(),
        updated_by: user.id,
    })
    .await?;

    record_audit(
        ctx.active_business.id,
        Some(user.id),
        "transaction.submitted_for_approval",
        "transaction",
        tx_record.id,
        serde_json::json!({ "reference": tx_record.reference }),
    )
    .await?;

    Ok(Redirect::back().with("status", "Transaksi diajukan untuk persetujuan."))
}

pub async fn approve(
    user: Authenticated<User>,
    session: Session,
    Params(transaction_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.post").await?;
    post_transaction(ctx.active_business.id, transaction_id, user.id).await?;

    Ok(Redirect::back().with("status", "Transaksi disetujui dan diposting ke buku besar."))
}

pub async fn reject(
    user: Authenticated<User>,
    session: Session,
    Params(transaction_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.post").await?;

    let mut tx_record = Transaction::query()
        .filter(Transaction::id.eq(transaction_id))
        .filter(Transaction::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if tx_record.status != "pending_approval" {
        return Err(laravel::abort(422));
    }

    update!(tx_record {
        status: "draft".to_string(),
        updated_by: user.id,
    })
    .await?;

    record_audit(
        ctx.active_business.id,
        Some(user.id),
        "transaction.approval_rejected",
        "transaction",
        tx_record.id,
        serde_json::json!({ "reference": tx_record.reference }),
    )
    .await?;

    Ok(Redirect::back().with("status", "Transaksi dikembalikan ke draft."))
}
