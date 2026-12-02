use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Account, Business, Category, Contact, User};

#[model]
pub struct RecurringTransaction {
    pub id: i64,
    pub business_id: i64,
    pub transaction_type: String,
    pub account_id: i64,
    pub destination_account_id: Option<i64>,
    pub category_id: Option<i64>,
    pub contact_id: Option<i64>,
    pub amount_minor: i64,
    pub description: String,
    pub frequency: String,
    pub next_run_date: Date,
    pub status: String,
    pub created_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to]
    pub account: BelongsTo<Account>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to]
    pub contact: BelongsTo<Option<Contact>>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
}

#[model]
pub struct AccountingPeriod {
    pub id: i64,
    pub business_id: i64,
    pub name: String,
    pub start_date: Date,
    pub end_date: Date,
    pub status: String,
    pub closed_by: Option<i64>,
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
}
