use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Business, Category, Contact, User};

#[model]
pub struct Invoice {
    pub id: i64,
    pub business_id: i64,
    pub contact_id: i64,
    pub invoice_number: String,
    pub issue_date: Date,
    pub due_date: Date,
    pub status: String,
    pub currency: String,
    pub subtotal_minor: i64,
    pub total_minor: i64,
    pub paid_minor: i64,
    pub notes: Option<String>,
    pub created_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to]
    pub contact: BelongsTo<Contact>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
}

#[model]
pub struct InvoiceItem {
    pub id: i64,
    pub business_id: i64,
    pub invoice_id: i64,
    pub category_id: Option<i64>,
    pub description: String,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub line_total_minor: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub invoice: BelongsTo<Invoice>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
}

#[model]
pub struct Bill {
    pub id: i64,
    pub business_id: i64,
    pub contact_id: i64,
    pub bill_number: String,
    pub issue_date: Date,
    pub due_date: Date,
    pub status: String,
    pub currency: String,
    pub total_minor: i64,
    pub paid_minor: i64,
    pub notes: Option<String>,
    pub created_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to]
    pub contact: BelongsTo<Contact>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
}

#[model]
pub struct BillItem {
    pub id: i64,
    pub business_id: i64,
    pub bill_id: i64,
    pub category_id: Option<i64>,
    pub description: String,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub line_total_minor: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub bill: BelongsTo<Bill>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
}
