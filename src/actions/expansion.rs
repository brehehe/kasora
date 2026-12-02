use laravel::db;
use laravel::model::{create, update};
use laravel::time::{ToSpan, civil::Date};
use serde::Serialize;

use crate::actions::ledger::{NewTransactionData, create_transaction, record_audit};
use crate::models::{
    AccountingPeriod, Bill, BillItem, Category, ChartOfAccount, Contact, Invoice, InvoiceItem,
    JournalEntry, JournalLine, RecurringTransaction,
};

pub struct LineItemInput {
    pub category_id: Option<i64>,
    pub description: String,
    pub quantity: i64,
    pub unit_price_minor: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct TrialBalanceRow {
    pub coa_id: i64,
    pub code: String,
    pub name: String,
    pub classification: String,
    pub debit_minor: i64,
    pub credit_minor: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct GeneralLedgerLine {
    pub entry_number: String,
    pub posting_date: String,
    pub entry_description: String,
    pub coa_code: String,
    pub coa_name: String,
    pub debit_minor: i64,
    pub credit_minor: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct FormalAccountingPayload {
    pub trial_balance: Vec<TrialBalanceRow>,
    pub trial_total_debit_minor: i64,
    pub trial_total_credit_minor: i64,
    pub total_revenue_minor: i64,
    pub total_expense_minor: i64,
    pub net_profit_minor: i64,
    pub total_assets_minor: i64,
    pub total_liabilities_minor: i64,
    pub total_equity_minor: i64,
    pub general_ledger: Vec<GeneralLedgerLine>,
}

pub async fn is_date_in_closed_period(business_id: i64, date: Date) -> laravel::Result<bool> {
    let closed = AccountingPeriod::query()
        .filter(AccountingPeriod::business_id.eq(business_id))
        .filter(AccountingPeriod::status.eq("closed"))
        .get()
        .await?;

    Ok(closed
        .into_iter()
        .any(|p| date >= p.start_date && date <= p.end_date))
}

pub async fn create_invoice_with_items(
    business_id: i64,
    contact_id: i64,
    issue_date: Date,
    due_date: Date,
    currency: String,
    notes: Option<String>,
    items: Vec<LineItemInput>,
    actor_id: i64,
) -> laravel::Result<Invoice> {
    let contact_ok = Contact::query()
        .filter(Contact::id.eq(contact_id))
        .filter(Contact::business_id.eq(business_id))
        .exists()
        .await?;
    if !contact_ok || items.is_empty() {
        return Err(laravel::abort(422));
    }

    let count = Invoice::query()
        .filter(Invoice::business_id.eq(business_id))
        .count()
        .await?;
    let invoice_number = format!("INV-{}-{:05}", business_id, count + 1);

    let subtotal: i64 = items
        .iter()
        .map(|i| i.quantity.saturating_mul(i.unit_price_minor))
        .sum();

    db::transaction(async |_| {
        let invoice = create!(Invoice {
            business_id,
            contact_id,
            invoice_number,
            issue_date,
            due_date,
            status: "sent".to_string(),
            currency,
            subtotal_minor: subtotal,
            total_minor: subtotal,
            paid_minor: 0,
            notes,
            created_by: actor_id,
        })
        .await?;

        for item in items {
            let line_total = item.quantity.saturating_mul(item.unit_price_minor);
            create!(InvoiceItem {
                business_id,
                invoice_id: invoice.id,
                category_id: item.category_id,
                description: item.description,
                quantity: item.quantity,
                unit_price_minor: item.unit_price_minor,
                line_total_minor: line_total,
            })
            .await?;
        }

        record_audit(
            business_id,
            Some(actor_id),
            "invoice.created",
            "invoice",
            invoice.id,
            serde_json::json!({ "invoice_number": invoice.invoice_number, "total_minor": subtotal }),
        )
        .await?;

        Ok(invoice)
    })
    .await
}

pub async fn record_invoice_payment(
    business_id: i64,
    invoice_id: i64,
    account_id: i64,
    amount_minor: i64,
    payment_date: Date,
    actor_id: i64,
) -> laravel::Result<Invoice> {
    let mut invoice = Invoice::query()
        .filter(Invoice::id.eq(invoice_id))
        .filter(Invoice::business_id.eq(business_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let remaining = invoice.total_minor - invoice.paid_minor;
    if amount_minor <= 0 || amount_minor > remaining || invoice.status == "void" {
        return Err(laravel::abort(422));
    }

    let first_cat_id = InvoiceItem::query()
        .filter(InvoiceItem::invoice_id.eq(invoice.id))
        .first()
        .await?
        .and_then(|i| i.category_id);

    let category_id = match first_cat_id {
        Some(cid) => cid,
        None => {
            Category::query()
                .filter(Category::business_id.eq(business_id))
                .filter(Category::kind.eq("income"))
                .first()
                .await?
                .ok_or_else(|| laravel::abort(422))?
                .id
        }
    };

    create_transaction(
        NewTransactionData {
            business_id,
            transaction_type: "income".to_string(),
            account_id,
            destination_account_id: None,
            category_id: Some(category_id),
            contact_id: Some(invoice.contact_id),
            amount_minor,
            currency: invoice.currency.clone(),
            transaction_date: payment_date,
            description: format!("Pembayaran {}", invoice.invoice_number),
            notes: None,
            idempotency_key: None,
            actor_id,
        },
        true,
    )
    .await?;

    let new_paid = invoice.paid_minor + amount_minor;
    let new_status = if new_paid >= invoice.total_minor {
        "paid"
    } else {
        "partial"
    };

    update!(invoice {
        paid_minor: new_paid,
        status: new_status.to_string(),
    })
    .await?;

    Ok(invoice)
}

pub async fn create_bill_with_items(
    business_id: i64,
    contact_id: i64,
    issue_date: Date,
    due_date: Date,
    currency: String,
    notes: Option<String>,
    items: Vec<LineItemInput>,
    actor_id: i64,
) -> laravel::Result<Bill> {
    let contact_ok = Contact::query()
        .filter(Contact::id.eq(contact_id))
        .filter(Contact::business_id.eq(business_id))
        .exists()
        .await?;
    if !contact_ok || items.is_empty() {
        return Err(laravel::abort(422));
    }

    let count = Bill::query()
        .filter(Bill::business_id.eq(business_id))
        .count()
        .await?;
    let bill_number = format!("BILL-{}-{:05}", business_id, count + 1);

    let total: i64 = items
        .iter()
        .map(|i| i.quantity.saturating_mul(i.unit_price_minor))
        .sum();

    db::transaction(async |_| {
        let bill = create!(Bill {
            business_id,
            contact_id,
            bill_number,
            issue_date,
            due_date,
            status: "approved".to_string(),
            currency,
            total_minor: total,
            paid_minor: 0,
            notes,
            created_by: actor_id,
        })
        .await?;

        for item in items {
            let line_total = item.quantity.saturating_mul(item.unit_price_minor);
            create!(BillItem {
                business_id,
                bill_id: bill.id,
                category_id: item.category_id,
                description: item.description,
                quantity: item.quantity,
                unit_price_minor: item.unit_price_minor,
                line_total_minor: line_total,
            })
            .await?;
        }

        record_audit(
            business_id,
            Some(actor_id),
            "bill.created",
            "bill",
            bill.id,
            serde_json::json!({ "bill_number": bill.bill_number, "total_minor": total }),
        )
        .await?;

        Ok(bill)
    })
    .await
}

pub async fn record_bill_payment(
    business_id: i64,
    bill_id: i64,
    account_id: i64,
    amount_minor: i64,
    payment_date: Date,
    actor_id: i64,
) -> laravel::Result<Bill> {
    let mut bill = Bill::query()
        .filter(Bill::id.eq(bill_id))
        .filter(Bill::business_id.eq(business_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let remaining = bill.total_minor - bill.paid_minor;
    if amount_minor <= 0 || amount_minor > remaining || bill.status == "void" {
        return Err(laravel::abort(422));
    }

    let first_cat_id = BillItem::query()
        .filter(BillItem::bill_id.eq(bill.id))
        .first()
        .await?
        .and_then(|i| i.category_id);

    let category_id = match first_cat_id {
        Some(cid) => cid,
        None => {
            Category::query()
                .filter(Category::business_id.eq(business_id))
                .filter(Category::kind.eq("expense"))
                .first()
                .await?
                .ok_or_else(|| laravel::abort(422))?
                .id
        }
    };

    create_transaction(
        NewTransactionData {
            business_id,
            transaction_type: "expense".to_string(),
            account_id,
            destination_account_id: None,
            category_id: Some(category_id),
            contact_id: Some(bill.contact_id),
            amount_minor,
            currency: bill.currency.clone(),
            transaction_date: payment_date,
            description: format!("Pembayaran {}", bill.bill_number),
            notes: None,
            idempotency_key: None,
            actor_id,
        },
        true,
    )
    .await?;

    let new_paid = bill.paid_minor + amount_minor;
    let new_status = if new_paid >= bill.total_minor {
        "paid"
    } else {
        "partial"
    };

    update!(bill {
        paid_minor: new_paid,
        status: new_status.to_string(),
    })
    .await?;

    Ok(bill)
}

pub async fn run_recurring_transaction(
    business_id: i64,
    recurring_id: i64,
    currency: String,
    actor_id: i64,
) -> laravel::Result<RecurringTransaction> {
    let mut rec = RecurringTransaction::query()
        .filter(RecurringTransaction::id.eq(recurring_id))
        .filter(RecurringTransaction::business_id.eq(business_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if rec.status != "active" {
        return Err(laravel::abort(422));
    }

    create_transaction(
        NewTransactionData {
            business_id,
            transaction_type: rec.transaction_type.clone(),
            account_id: rec.account_id,
            destination_account_id: rec.destination_account_id,
            category_id: rec.category_id,
            contact_id: rec.contact_id,
            amount_minor: rec.amount_minor,
            currency,
            transaction_date: rec.next_run_date,
            description: rec.description.clone(),
            notes: Some("Dijalankan dari transaksi berulang".to_string()),
            idempotency_key: None,
            actor_id,
        },
        true,
    )
    .await?;

    let next_date = match rec.frequency.as_str() {
        "weekly" => rec.next_run_date.checked_add(7.days()).unwrap_or(rec.next_run_date),
        "yearly" => rec.next_run_date.checked_add(1.year()).unwrap_or(rec.next_run_date),
        _ => rec.next_run_date.checked_add(1.month()).unwrap_or(rec.next_run_date),
    };

    update!(rec { next_run_date: next_date }).await?;

    Ok(rec)
}

pub async fn close_accounting_period(
    business_id: i64,
    name: String,
    start_date: Date,
    end_date: Date,
    actor_id: i64,
) -> laravel::Result<AccountingPeriod> {
    if end_date < start_date {
        return Err(laravel::abort(422));
    }

    let period = create!(AccountingPeriod {
        business_id,
        name,
        start_date,
        end_date,
        status: "closed".to_string(),
        closed_by: Some(actor_id),
        closed_at: Some(laravel::now()),
    })
    .await?;

    record_audit(
        business_id,
        Some(actor_id),
        "period.closed",
        "accounting_period",
        period.id,
        serde_json::json!({
            "name": period.name,
            "start_date": period.start_date.to_string(),
            "end_date": period.end_date.to_string(),
        }),
    )
    .await?;

    Ok(period)
}

pub async fn build_formal_accounting_reports(
    business_id: i64,
) -> laravel::Result<FormalAccountingPayload> {
    let coas = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(business_id))
        .order_by(ChartOfAccount::code.asc())
        .get()
        .await?;

    let entries = JournalEntry::query()
        .filter(JournalEntry::business_id.eq(business_id))
        .order_by(JournalEntry::posting_date.desc())
        .order_by(JournalEntry::id.desc())
        .get()
        .await?;

    let lines = JournalLine::query()
        .filter(JournalLine::business_id.eq(business_id))
        .order_by(JournalLine::id.desc())
        .get()
        .await?;

    let mut trial_balance = Vec::with_capacity(coas.len());
    let mut trial_total_debit_minor = 0_i64;
    let mut trial_total_credit_minor = 0_i64;
    let mut total_revenue_minor = 0_i64;
    let mut total_expense_minor = 0_i64;
    let mut total_assets_minor = 0_i64;
    let mut total_liabilities_minor = 0_i64;
    let mut total_equity_minor = 0_i64;

    for coa in &coas {
        let debit_minor: i64 = lines
            .iter()
            .filter(|l| l.chart_of_account_id == coa.id)
            .map(|l| l.debit_minor)
            .sum();
        let credit_minor: i64 = lines
            .iter()
            .filter(|l| l.chart_of_account_id == coa.id)
            .map(|l| l.credit_minor)
            .sum();

        trial_total_debit_minor += debit_minor;
        trial_total_credit_minor += credit_minor;

        match coa.classification.as_str() {
            "revenue" => total_revenue_minor += credit_minor - debit_minor,
            "expense" => total_expense_minor += debit_minor - credit_minor,
            "asset" => total_assets_minor += debit_minor - credit_minor,
            "liability" => total_liabilities_minor += credit_minor - debit_minor,
            "equity" => total_equity_minor += credit_minor - debit_minor,
            _ => {}
        }

        if debit_minor > 0 || credit_minor > 0 {
            trial_balance.push(TrialBalanceRow {
                coa_id: coa.id,
                code: coa.code.clone(),
                name: coa.name.clone(),
                classification: coa.classification.clone(),
                debit_minor,
                credit_minor,
            });
        }
    }

    let general_ledger = lines
        .iter()
        .take(50)
        .map(|l| {
            let entry = entries.iter().find(|e| e.id == l.journal_entry_id);
            let coa = coas.iter().find(|c| c.id == l.chart_of_account_id);
            GeneralLedgerLine {
                entry_number: entry.map(|e| e.entry_number.clone()).unwrap_or_default(),
                posting_date: entry.map(|e| e.posting_date.to_string()).unwrap_or_default(),
                entry_description: entry.map(|e| e.description.clone()).unwrap_or_default(),
                coa_code: coa.map(|c| c.code.clone()).unwrap_or_default(),
                coa_name: coa.map(|c| c.name.clone()).unwrap_or_default(),
                debit_minor: l.debit_minor,
                credit_minor: l.credit_minor,
            }
        })
        .collect();

    Ok(FormalAccountingPayload {
        trial_balance,
        trial_total_debit_minor,
        trial_total_credit_minor,
        total_revenue_minor,
        total_expense_minor,
        net_profit_minor: total_revenue_minor - total_expense_minor,
        total_assets_minor,
        total_liabilities_minor,
        total_equity_minor,
        general_ledger,
    })
}
