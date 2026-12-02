use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;

use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::{Attachment, Transaction, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadAttachmentInput {
    #[validate(required, extensions("png", "jpg", "jpeg", "webp", "pdf"), max_kilobytes(5120))]
    file: UploadedFile,
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Params(transaction_id): Params<i64>,
    Valid(form): Valid<UploadAttachmentInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.create").await?;

    let tx_exists = Transaction::query()
        .filter(Transaction::id.eq(transaction_id))
        .filter(Transaction::business_id.eq(ctx.active_business.id))
        .exists()
        .await?;
    if !tx_exists {
        return Err(laravel::abort(404));
    }

    let original_filename = form.file.client_name().to_string();
    let mime_type = form
        .file
        .content_type()
        .unwrap_or("application/octet-stream")
        .to_string();
    let size_bytes = form.file.size() as i64;
    let folder = format!("receipts/{}", ctx.active_business.id);
    let storage_path = form.file.store(&folder).await?;

    create!(Attachment {
        business_id: ctx.active_business.id,
        attachable_type: "transaction".to_string(),
        attachable_id: transaction_id,
        disk: "local".to_string(),
        storage_path,
        original_filename,
        mime_type,
        size_bytes,
        uploaded_by: user.id,
    })
    .await?;

    Ok(Redirect::back().with("status", "Bukti transaksi berhasil diunggah."))
}

pub async fn show(
    user: Authenticated<User>,
    session: Session,
    Params(attachment_id): Params<i64>,
) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Err(laravel::abort(403));
    };

    let att = Attachment::query()
        .filter(Attachment::id.eq(attachment_id))
        .filter(Attachment::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let bytes = storage::disk(&att.disk)?.get(&att.storage_path).await?;
    let safe_name = att.original_filename.replace('"', "");

    Ok(Response::new(bytes)
        .with_header("content-type", &att.mime_type)
        .with_header(
            "content-disposition",
            format!("attachment; filename=\"{safe_name}\""),
        ))
}

pub async fn destroy(
    user: Authenticated<User>,
    session: Session,
    Params(attachment_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.create").await?;

    let att = Attachment::query()
        .filter(Attachment::id.eq(attachment_id))
        .filter(Attachment::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404));

    let att = att?;
    let _ = storage::disk(&att.disk)?.delete(&att.storage_path).await;
    att.delete().await?;

    Ok(Redirect::back().with("status", "Lampiran berhasil dihapus."))
}
