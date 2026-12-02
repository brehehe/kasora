use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Account, Business};

#[model]
pub struct SubscriptionPlan {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub monthly_price_minor: i64,
    pub max_members: i32,
    pub max_accounts: i32,
    pub features_json: String,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct WorkspaceSubscription {
    pub id: i64,
    pub business_id: i64,
    pub plan_id: i64,
    pub status: String,
    pub billing_cycle: String,
    pub current_period_start: Date,
    pub current_period_end: Date,
    pub payment_provider: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to(foreign_key = "plan_id")]
    pub plan: BelongsTo<SubscriptionPlan>,
}

#[model]
pub struct BankStatementLine {
    pub id: i64,
    pub business_id: i64,
    pub account_id: i64,
    pub statement_date: Date,
    pub description: String,
    pub amount_minor: i64,
    pub reference: Option<String>,
    pub matched_transaction_id: Option<i64>,
    pub status: String,
    pub imported_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to]
    pub account: BelongsTo<Account>,
}
