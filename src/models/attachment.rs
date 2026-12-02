use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Business, User};

#[model]
pub struct Attachment {
    pub id: i64,
    pub business_id: i64,
    pub attachable_type: String,
    pub attachable_id: i64,
    pub disk: String,
    #[serde(skip)]
    pub storage_path: String,
    pub original_filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub uploaded_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to(foreign_key = "uploaded_by")]
    pub uploader: BelongsTo<User>,
}
