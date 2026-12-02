use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Business, ChartOfAccount};

#[model]
pub struct Account {
    pub id: i64,
    pub business_id: i64,
    pub chart_of_account_id: i64,
    pub name: String,
    pub account_type: String,
    pub currency: String,
    pub opening_balance_minor: i64,
    pub opening_balance_date: Date,
    pub current_balance_minor: i64,
    pub account_number: Option<String>,
    pub institution_name: Option<String>,
    pub description: Option<String>,
    pub status: String,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to]
    pub chart_of_account: BelongsTo<ChartOfAccount>,
}
