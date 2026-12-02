use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Business;

#[model]
pub struct ChartOfAccount {
    pub id: i64,
    pub business_id: i64,
    pub code: String,
    pub name: String,
    pub classification: String,
    pub is_system: bool,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
}

#[model]
pub struct Category {
    pub id: i64,
    pub business_id: i64,
    pub chart_of_account_id: i64,
    pub name: String,
    pub kind: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub is_default: bool,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to]
    pub chart_of_account: BelongsTo<ChartOfAccount>,
}
