use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Business, Category, User};

#[model]
pub struct Budget {
    pub id: i64,
    pub business_id: i64,
    pub name: String,
    pub period_type: String,
    pub start_date: Date,
    pub end_date: Date,
    pub status: String,
    pub created_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
}

#[model]
pub struct BudgetItem {
    pub id: i64,
    pub business_id: i64,
    pub budget_id: i64,
    pub category_id: i64,
    pub planned_amount_minor: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub budget: BelongsTo<Budget>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
}
