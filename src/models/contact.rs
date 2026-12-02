use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Business;

#[model]
pub struct Contact {
    pub id: i64,
    pub business_id: i64,
    pub contact_type: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub company: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
}
