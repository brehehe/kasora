use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;

use crate::models::{
    Account, AuditLog, Category, ChartOfAccount, Contact, JournalEntry, JournalLine, Transaction,
};

pub struct NewAccountData {
    pub business_id: i64,
    pub chart_of_account_id: i64,
    pub name: String,
    pub account_type: String,
    pub currency: String,
    pub opening_balance_minor: i64,
    pub opening_balance_date: Date,
    pub account_number: Option<String>,
    pub institution_name: Option<String>,
    pub description: Option<String>,
    pub actor_id: i64,
}

pub struct NewTransactionData {
    pub business_id: i64,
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
    pub idempotency_key: Option<String>,
    pub actor_id: i64,
}

async fn next_entry_number(business_id: i64, prefix: &str) -> laravel::Result<String> {
    let count = JournalEntry::query()
        .filter(JournalEntry::business_id.eq(business_id))
        .count()
        .await?;
    Ok(format!("{prefix}-{}-{:05}", business_id, count + 1))
}

async fn next_transaction_ref(business_id: i64) -> laravel::Result<String> {
    let count = Transaction::query()
        .filter(Transaction::business_id.eq(business_id))
        .count()
        .await?;
    Ok(format!("TRX-{}-{:05}", business_id, count + 1))
}

pub async fn record_audit(
    business_id: i64,
    actor_id: Option<i64>,
    action: &str,
    subject_type: &str,
    subject_id: i64,
    metadata: serde_json::Value,
) -> laravel::Result<()> {
    create!(AuditLog {
        business_id,
        actor_id,
        action: action.to_string(),
        subject_type: subject_type.to_string(),
        subject_id,
        metadata: metadata.to_string(),
        ip_address: None::<String>,
    })
    .await?;

    Ok(())
}

pub async fn create_account_with_opening_balance(data: NewAccountData) -> laravel::Result<Account> {
    let coa = ChartOfAccount::query()
        .filter(ChartOfAccount::id.eq(data.chart_of_account_id))
        .filter(ChartOfAccount::business_id.eq(data.business_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(422))?;

    db::transaction(async |_| {
        let account = create!(Account {
            business_id: data.business_id,
            chart_of_account_id: coa.id,
            name: data.name,
            account_type: data.account_type,
            currency: data.currency,
            opening_balance_minor: data.opening_balance_minor,
            opening_balance_date: data.opening_balance_date,
            current_balance_minor: data.opening_balance_minor,
            account_number: data.account_number,
            institution_name: data.institution_name,
            description: data.description,
            status: "active".to_string(),
        })
        .await?;

        if data.opening_balance_minor > 0 {
            let equity_coa = ChartOfAccount::query()
                .filter(ChartOfAccount::business_id.eq(data.business_id))
                .filter(ChartOfAccount::classification.eq("equity"))
                .first()
                .await?
                .ok_or_else(|| laravel::Error::msg("equity chart of account missing"))?;

            let entry_number = next_entry_number(data.business_id, "OB").await?;
            let entry = create!(JournalEntry {
                business_id: data.business_id,
                entry_number,
                source_type: "opening_balance".to_string(),
                source_id: Some(account.id),
                reversed_entry_id: None::<i64>,
                posting_date: data.opening_balance_date,
                description: format!("Saldo awal {}", account.name),
                status: "posted".to_string(),
                created_by: data.actor_id,
            })
            .await?;

            create!(JournalLine {
                business_id: data.business_id,
                journal_entry_id: entry.id,
                chart_of_account_id: coa.id,
                account_id: Some(account.id),
                debit_minor: data.opening_balance_minor,
                credit_minor: 0,
                memo: Some("Saldo awal akun".to_string()),
            })
            .await?;

            create!(JournalLine {
                business_id: data.business_id,
                journal_entry_id: entry.id,
                chart_of_account_id: equity_coa.id,
                account_id: None::<i64>,
                debit_minor: 0,
                credit_minor: data.opening_balance_minor,
                memo: Some("Ekuitas saldo awal".to_string()),
            })
            .await?;
        }

        record_audit(
            data.business_id,
            Some(data.actor_id),
            "account.created",
            "account",
            account.id,
            serde_json::json!({
                "name": account.name,
                "opening_balance_minor": data.opening_balance_minor,
            }),
        )
        .await?;

        Ok(account)
    })
    .await
}

pub async fn create_transaction(
    data: NewTransactionData,
    post_now: bool,
) -> laravel::Result<Transaction> {
    if let Some(ref key) = data.idempotency_key
        && !key.trim().is_empty()
        && let Some(existing) = Transaction::query()
            .filter(Transaction::business_id.eq(data.business_id))
            .filter(Transaction::idempotency_key.eq(key.trim()))
            .first()
            .await?
    {
        return Ok(existing);
    }

    validate_transaction_relations(
        data.business_id,
        &data.transaction_type,
        data.account_id,
        data.destination_account_id,
        data.category_id,
        data.contact_id,
    )
    .await?;

    let reference = next_transaction_ref(data.business_id).await?;
    let idempotency = data.idempotency_key.filter(|k| !k.trim().is_empty());

    let tx_record = create!(Transaction {
        business_id: data.business_id,
        reference,
        transaction_type: data.transaction_type,
        account_id: data.account_id,
        destination_account_id: data.destination_account_id,
        category_id: data.category_id,
        contact_id: data.contact_id,
        amount_minor: data.amount_minor,
        currency: data.currency,
        transaction_date: data.transaction_date,
        description: data.description,
        notes: data.notes,
        status: "draft".to_string(),
        idempotency_key: idempotency,
        created_by: data.actor_id,
        updated_by: data.actor_id,
    })
    .await?;

    if post_now {
        return post_transaction(data.business_id, tx_record.id, data.actor_id).await;
    }

    Ok(tx_record)
}

pub async fn validate_transaction_relations(
    business_id: i64,
    tx_type: &str,
    account_id: i64,
    destination_account_id: Option<i64>,
    category_id: Option<i64>,
    contact_id: Option<i64>,
) -> laravel::Result<()> {
    let source = Account::query()
        .filter(Account::id.eq(account_id))
        .filter(Account::business_id.eq(business_id))
        .filter(Account::status.eq("active"))
        .first()
        .await?;
    if source.is_none() {
        return Err(laravel::abort(422));
    }

    match tx_type {
        "transfer" => {
            let Some(dest_id) = destination_account_id else {
                return Err(laravel::abort(422));
            };
            if dest_id == account_id {
                return Err(laravel::abort(422));
            }
            let dest = Account::query()
                .filter(Account::id.eq(dest_id))
                .filter(Account::business_id.eq(business_id))
                .filter(Account::status.eq("active"))
                .first()
                .await?;
            if dest.is_none() {
                return Err(laravel::abort(422));
            }
        }
        "income" | "expense" => {
            let Some(cat_id) = category_id else {
                return Err(laravel::abort(422));
            };
            let cat = Category::query()
                .filter(Category::id.eq(cat_id))
                .filter(Category::business_id.eq(business_id))
                .filter(Category::kind.eq(tx_type))
                .filter(Category::archived_at.is_null())
                .first()
                .await?;
            if cat.is_none() {
                return Err(laravel::abort(422));
            }
        }
        _ => return Err(laravel::abort(422)),
    }

    if let Some(cid) = contact_id {
        let contact_exists = Contact::query()
            .filter(Contact::id.eq(cid))
            .filter(Contact::business_id.eq(business_id))
            .filter(Contact::archived_at.is_null())
            .exists()
            .await?;
        if !contact_exists {
            return Err(laravel::abort(422));
        }
    }

    Ok(())
}

pub async fn post_transaction(
    business_id: i64,
    transaction_id: i64,
    actor_id: i64,
) -> laravel::Result<Transaction> {
    db::transaction(async |_| {
        let mut tx_record = Transaction::query()
            .filter(Transaction::id.eq(transaction_id))
            .filter(Transaction::business_id.eq(business_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if tx_record.status != "draft" && tx_record.status != "pending_approval" {
            return Err(laravel::abort(422));
        }

        if crate::actions::expansion::is_date_in_closed_period(
            business_id,
            tx_record.transaction_date,
        )
        .await?
        {
            return Err(laravel::abort(422));
        }

        let mut source_account = Account::query()
            .filter(Account::id.eq(tx_record.account_id))
            .filter(Account::business_id.eq(business_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let entry_number = next_entry_number(business_id, "JE").await?;
        let entry = create!(JournalEntry {
            business_id,
            entry_number,
            source_type: "transaction".to_string(),
            source_id: Some(tx_record.id),
            reversed_entry_id: None::<i64>,
            posting_date: tx_record.transaction_date,
            description: tx_record.description.clone(),
            status: "posted".to_string(),
            created_by: actor_id,
        })
        .await?;

        let amount = tx_record.amount_minor;

        match tx_record.transaction_type.as_str() {
            "income" => {
                let category = Category::find_or_fail(
                    tx_record.category_id.ok_or_else(|| laravel::abort(422))?,
                )
                .await?;

                let next_balance = source_account.current_balance_minor + amount;
                update!(source_account { current_balance_minor: next_balance }).await?;

                create!(JournalLine {
                    business_id,
                    journal_entry_id: entry.id,
                    chart_of_account_id: source_account.chart_of_account_id,
                    account_id: Some(source_account.id),
                    debit_minor: amount,
                    credit_minor: 0,
                    memo: Some(tx_record.description.clone()),
                })
                .await?;

                create!(JournalLine {
                    business_id,
                    journal_entry_id: entry.id,
                    chart_of_account_id: category.chart_of_account_id,
                    account_id: None::<i64>,
                    debit_minor: 0,
                    credit_minor: amount,
                    memo: Some(category.name),
                })
                .await?;
            }
            "expense" => {
                let category = Category::find_or_fail(
                    tx_record.category_id.ok_or_else(|| laravel::abort(422))?,
                )
                .await?;

                let next_balance = source_account.current_balance_minor - amount;
                update!(source_account { current_balance_minor: next_balance }).await?;

                create!(JournalLine {
                    business_id,
                    journal_entry_id: entry.id,
                    chart_of_account_id: category.chart_of_account_id,
                    account_id: None::<i64>,
                    debit_minor: amount,
                    credit_minor: 0,
                    memo: Some(category.name),
                })
                .await?;

                create!(JournalLine {
                    business_id,
                    journal_entry_id: entry.id,
                    chart_of_account_id: source_account.chart_of_account_id,
                    account_id: Some(source_account.id),
                    debit_minor: 0,
                    credit_minor: amount,
                    memo: Some(tx_record.description.clone()),
                })
                .await?;
            }
            "transfer" => {
                let dest_id = tx_record
                    .destination_account_id
                    .ok_or_else(|| laravel::abort(422))?;
                let mut dest_account = Account::query()
                    .filter(Account::id.eq(dest_id))
                    .filter(Account::business_id.eq(business_id))
                    .first()
                    .await?
                    .ok_or_else(|| laravel::abort(404))?;

                let next_source = source_account.current_balance_minor - amount;
                let next_dest = dest_account.current_balance_minor + amount;
                update!(source_account { current_balance_minor: next_source }).await?;
                update!(dest_account { current_balance_minor: next_dest }).await?;

                create!(JournalLine {
                    business_id,
                    journal_entry_id: entry.id,
                    chart_of_account_id: dest_account.chart_of_account_id,
                    account_id: Some(dest_account.id),
                    debit_minor: amount,
                    credit_minor: 0,
                    memo: Some(format!("Transfer masuk dari {}", source_account.name)),
                })
                .await?;

                create!(JournalLine {
                    business_id,
                    journal_entry_id: entry.id,
                    chart_of_account_id: source_account.chart_of_account_id,
                    account_id: Some(source_account.id),
                    debit_minor: 0,
                    credit_minor: amount,
                    memo: Some(format!("Transfer keluar ke {}", dest_account.name)),
                })
                .await?;
            }
            _ => return Err(laravel::abort(422)),
        }

        let now = laravel::now();
        update!(tx_record {
            status: "posted".to_string(),
            posted_at: Some(now),
            updated_by: actor_id,
        })
        .await?;

        record_audit(
            business_id,
            Some(actor_id),
            "transaction.posted",
            "transaction",
            tx_record.id,
            serde_json::json!({
                "reference": tx_record.reference,
                "amount_minor": amount,
                "journal_entry_id": entry.id,
            }),
        )
        .await?;

        Ok(tx_record)
    })
    .await
}

pub async fn reverse_transaction(
    business_id: i64,
    transaction_id: i64,
    actor_id: i64,
) -> laravel::Result<Transaction> {
    db::transaction(async |_| {
        let mut tx_record = Transaction::query()
            .filter(Transaction::id.eq(transaction_id))
            .filter(Transaction::business_id.eq(business_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if tx_record.status != "posted" {
            return Err(laravel::abort(422));
        }

        if crate::actions::expansion::is_date_in_closed_period(
            business_id,
            laravel::time::today(),
        )
        .await?
        {
            return Err(laravel::abort(422));
        }

        let mut orig_entry = JournalEntry::query()
            .filter(JournalEntry::business_id.eq(business_id))
            .filter(JournalEntry::source_type.eq("transaction"))
            .filter(JournalEntry::source_id.eq(tx_record.id))
            .filter(JournalEntry::status.eq("posted"))
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("original journal entry not found"))?;

        let orig_lines = JournalLine::query()
            .filter(JournalLine::journal_entry_id.eq(orig_entry.id))
            .get()
            .await?;

        let entry_number = next_entry_number(business_id, "REV").await?;
        let reversal_entry = create!(JournalEntry {
            business_id,
            entry_number,
            source_type: "reversal".to_string(),
            source_id: Some(tx_record.id),
            reversed_entry_id: Some(orig_entry.id),
            posting_date: laravel::time::today(),
            description: format!("Pembalikan {}", tx_record.reference),
            status: "posted".to_string(),
            created_by: actor_id,
        })
        .await?;

        for line in orig_lines {
            create!(JournalLine {
                business_id,
                journal_entry_id: reversal_entry.id,
                chart_of_account_id: line.chart_of_account_id,
                account_id: line.account_id,
                debit_minor: line.credit_minor,
                credit_minor: line.debit_minor,
                memo: Some(format!("Pembalikan {}", tx_record.reference)),
            })
            .await?;
        }

        let mut source_account = Account::query()
            .filter(Account::id.eq(tx_record.account_id))
            .filter(Account::business_id.eq(business_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let amount = tx_record.amount_minor;
        match tx_record.transaction_type.as_str() {
            "income" => {
                let next_balance = source_account.current_balance_minor - amount;
                update!(source_account { current_balance_minor: next_balance }).await?;
            }
            "expense" => {
                let next_balance = source_account.current_balance_minor + amount;
                update!(source_account { current_balance_minor: next_balance }).await?;
            }
            "transfer" => {
                let dest_id = tx_record
                    .destination_account_id
                    .ok_or_else(|| laravel::abort(422))?;
                let mut dest_account = Account::query()
                    .filter(Account::id.eq(dest_id))
                    .filter(Account::business_id.eq(business_id))
                    .first()
                    .await?
                    .ok_or_else(|| laravel::abort(404))?;

                let next_source = source_account.current_balance_minor + amount;
                let next_dest = dest_account.current_balance_minor - amount;
                update!(source_account { current_balance_minor: next_source }).await?;
                update!(dest_account { current_balance_minor: next_dest }).await?;
            }
            _ => return Err(laravel::abort(422)),
        }

        update!(orig_entry { status: "reversed".to_string() }).await?;
        let now = laravel::now();
        update!(tx_record {
            status: "reversed".to_string(),
            reversed_at: Some(now),
            updated_by: actor_id,
        })
        .await?;

        record_audit(
            business_id,
            Some(actor_id),
            "transaction.reversed",
            "transaction",
            tx_record.id,
            serde_json::json!({
                "reference": tx_record.reference,
                "reversal_entry_id": reversal_entry.id,
            }),
        )
        .await?;

        Ok(tx_record)
    })
    .await
}
