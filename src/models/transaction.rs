use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Account, Business, Category, ChartOfAccount, Contact, User};

#[model]
pub struct Transaction {
    pub id: i64,
    pub business_id: i64,
    pub reference: String,
    pub transaction_type: String,
    pub account_id: i64,
    pub destination_account_id: Option<i64>,
    pub category_id: Option<i64>,
    pub contact_id: Option<i64>,
    pub amount_minor: i64,
    pub currency: String,
    pub transaction_date: Date,
    pub description: String,
    pub notes: Option<String>,
    pub status: String,
    pub idempotency_key: Option<String>,
    pub posted_at: Option<Timestamp>,
    pub reversed_at: Option<Timestamp>,
    pub created_by: i64,
    pub updated_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to]
    pub account: BelongsTo<Account>,
    #[belongs_to(foreign_key = "destination_account_id")]
    pub destination_account: BelongsTo<Option<Account>>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to]
    pub contact: BelongsTo<Option<Contact>>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
}

#[model]
pub struct JournalEntry {
    pub id: i64,
    pub business_id: i64,
    pub entry_number: String,
    pub source_type: String,
    pub source_id: Option<i64>,
    pub reversed_entry_id: Option<i64>,
    pub posting_date: Date,
    pub description: String,
    pub status: String,
    pub created_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
}

#[model]
pub struct JournalLine {
    pub id: i64,
    pub business_id: i64,
    pub journal_entry_id: i64,
    pub chart_of_account_id: i64,
    pub account_id: Option<i64>,
    pub debit_minor: i64,
    pub credit_minor: i64,
    pub memo: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub journal_entry: BelongsTo<JournalEntry>,
    #[belongs_to]
    pub chart_of_account: BelongsTo<ChartOfAccount>,
}

#[model]
pub struct AuditLog {
    pub id: i64,
    pub business_id: i64,
    pub actor_id: Option<i64>,
    pub action: String,
    pub subject_type: String,
    pub subject_id: i64,
    pub metadata: String,
    pub ip_address: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
