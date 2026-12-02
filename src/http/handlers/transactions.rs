use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::ledger::{
    NewTransactionData, create_transaction, validate_transaction_relations,
};
use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::{
    Account, Attachment, Category, ChartOfAccount, Contact, JournalEntry, JournalLine, Transaction,
    User,
};

#[derive(Clone, Debug, Serialize)]
pub struct TransactionRow {
    pub id: i64,
    pub reference: String,
    pub transaction_type: String,
    pub account_id: i64,
    pub account_name: String,
    pub destination_account_id: Option<i64>,
    pub destination_account_name: Option<String>,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub contact_id: Option<i64>,
    pub contact_name: Option<String>,
    pub amount_minor: i64,
    pub currency: String,
    pub transaction_date: String,
    pub description: String,
    pub notes: Option<String>,
    pub status: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct JournalLineRow {
    pub id: i64,
    pub coa_code: String,
    pub coa_name: String,
    pub debit_minor: i64,
    pub credit_minor: i64,
    pub memo: Option<String>,
}

#[laravel::query]
pub struct TransactionFilters {
    pub search: Option<String>,
    pub transaction_type: Option<String>,
    pub status: Option<String>,
    pub account_id: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateTransactionInput {
    #[validate(required)]
    transaction_type: String,
    account_id: i64,
    destination_account_id: Option<i64>,
    category_id: Option<i64>,
    contact_id: Option<i64>,
    #[validate(min_value(1))]
    amount_minor: i64,
    #[validate(required)]
    transaction_date: String,
    #[validate(required, max_length(255))]
    description: String,
    #[validate(max_length(1000))]
    notes: Option<String>,
    idempotency_key: Option<String>,
    #[serde(default)]
    post_now: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateDraftInput {
    #[validate(required)]
    transaction_type: String,
    account_id: i64,
    destination_account_id: Option<i64>,
    category_id: Option<i64>,
    contact_id: Option<i64>,
    #[validate(min_value(1))]
    amount_minor: i64,
    #[validate(required)]
    transaction_date: String,
    #[validate(required, max_length(255))]
    description: String,
    #[validate(max_length(1000))]
    notes: Option<String>,
}

pub async fn index(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<TransactionFilters>,
) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let biz_id = ctx.active_business.id;
    let mut query = Transaction::query().filter(Transaction::business_id.eq(biz_id));

    if let Some(ref t) = filters.transaction_type
        && !t.is_empty()
    {
        query = query.filter(Transaction::transaction_type.eq(t.as_str()));
    }
    if let Some(ref s) = filters.status
        && !s.is_empty()
    {
        query = query.filter(Transaction::status.eq(s.as_str()));
    }
    if let Some(acc_id) = filters.account_id {
        query = query.filter(Transaction::account_id.eq(acc_id));
    }
    if let Some(ref q) = filters.search
        && !q.trim().is_empty()
    {
        let term = q.trim();
        query = query.filter(
            Transaction::description.contains(term) | Transaction::reference.contains(term),
        );
    }

    let raw_transactions = query
        .order_by(Transaction::transaction_date.desc())
        .order_by(Transaction::id.desc())
        .limit(100)
        .get()
        .await?;

    let accounts = Account::query()
        .filter(Account::business_id.eq(biz_id))
        .order_by(Account::name.asc())
        .get()
        .await?;

    let categories = Category::query()
        .filter(Category::business_id.eq(biz_id))
        .filter(Category::archived_at.is_null())
        .order_by(Category::name.asc())
        .get()
        .await?;

    let contacts = Contact::query()
        .filter(Contact::business_id.eq(biz_id))
        .filter(Contact::archived_at.is_null())
        .order_by(Contact::name.asc())
        .get()
        .await?;

    let rows: Vec<TransactionRow> = raw_transactions
        .into_iter()
        .map(|t| build_row(t, &accounts, &categories, &contacts))
        .collect();

    Ok(inertia::render(
        "transactions/Index",
        props! {
            transactions => rows,
            accounts => accounts.into_iter().filter(|a| a.status == "active").collect::<Vec<_>>(),
            categories => categories,
            contacts => contacts,
            filters => props! {
                search => filters.search.unwrap_or_default(),
                transaction_type => filters.transaction_type.unwrap_or_default(),
                status => filters.status.unwrap_or_default(),
                account_id => filters.account_id,
            },
        },
    )
    .into_response())
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<CreateTransactionInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.create").await?;

    if form.post_now && !ctx.has_permission("transactions.post") {
        return Err(laravel::abort(403));
    }

    let tx_date: Date = form
        .transaction_date
        .parse()
        .map_err(|_| laravel::abort(422))?;

    let created = create_transaction(
        NewTransactionData {
            business_id: ctx.active_business.id,
            transaction_type: form.transaction_type,
            account_id: form.account_id,
            destination_account_id: form.destination_account_id,
            category_id: form.category_id,
            contact_id: form.contact_id,
            amount_minor: form.amount_minor,
            currency: ctx.active_business.currency.clone(),
            transaction_date: tx_date,
            description: form.description,
            notes: form.notes.filter(|s| !s.is_empty()),
            idempotency_key: form.idempotency_key,
            actor_id: user.id,
        },
        form.post_now,
    )
    .await?;

    let msg = if created.status == "posted" {
        "Transaksi berhasil dicatat dan diposting ke buku besar."
    } else {
        "Draft transaksi berhasil disimpan."
    };

    Ok(Redirect::to("/transactions").with("status", msg))
}

pub async fn show(
    user: Authenticated<User>,
    session: Session,
    Params(transaction_id): Params<i64>,
) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let biz_id = ctx.active_business.id;
    let tx_record = Transaction::query()
        .filter(Transaction::id.eq(transaction_id))
        .filter(Transaction::business_id.eq(biz_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let accounts = Account::query().filter(Account::business_id.eq(biz_id)).get().await?;
    let categories = Category::query().filter(Category::business_id.eq(biz_id)).get().await?;
    let contacts = Contact::query().filter(Contact::business_id.eq(biz_id)).get().await?;
    let coas = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(biz_id))
        .get()
        .await?;

    let row = build_row(tx_record, &accounts, &categories, &contacts);

    let entries = JournalEntry::query()
        .filter(JournalEntry::business_id.eq(biz_id))
        .filter(JournalEntry::source_id.eq(row.id))
        .order_by(JournalEntry::id.asc())
        .get()
        .await?;

    let mut journal_lines = Vec::new();
    for entry in &entries {
        let lines = JournalLine::query()
            .filter(JournalLine::journal_entry_id.eq(entry.id))
            .get()
            .await?;

        for line in lines {
            let coa = coas.iter().find(|c| c.id == line.chart_of_account_id);
            journal_lines.push(JournalLineRow {
                id: line.id,
                coa_code: coa.map(|c| c.code.clone()).unwrap_or_default(),
                coa_name: coa.map(|c| c.name.clone()).unwrap_or_default(),
                debit_minor: line.debit_minor,
                credit_minor: line.credit_minor,
                memo: line.memo,
            });
        }
    }

    let attachments = Attachment::query()
        .filter(Attachment::business_id.eq(biz_id))
        .filter(Attachment::attachable_type.eq("transaction"))
        .filter(Attachment::attachable_id.eq(row.id))
        .order_by(Attachment::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "transactions/Show",
        props! {
            transaction => row,
            journal_lines => journal_lines,
            attachments => attachments,
            accounts => accounts.into_iter().filter(|a| a.status == "active").collect::<Vec<_>>(),
            categories => categories.into_iter().filter(|c| c.archived_at.is_none()).collect::<Vec<_>>(),
            contacts => contacts.into_iter().filter(|c| c.archived_at.is_none()).collect::<Vec<_>>(),
        },
    )
    .into_response())
}

pub async fn update(
    user: Authenticated<User>,
    session: Session,
    Params(transaction_id): Params<i64>,
    Valid(form): Valid<UpdateDraftInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "transactions.create").await?;

    let mut tx_record = Transaction::query()
        .filter(Transaction::id.eq(transaction_id))
        .filter(Transaction::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if tx_record.status != "draft" {
        return Err(laravel::abort(422));
    }

    let tx_date: Date = form
        .transaction_date
        .parse()
        .map_err(|_| laravel::abort(422))?;

    validate_transaction_relations(
        ctx.active_business.id,
        &form.transaction_type,
        form.account_id,
        form.destination_account_id,
        form.category_id,
        form.contact_id,
    )
    .await?;

    update!(tx_record {
        transaction_type: form.transaction_type,
        account_id: form.account_id,
        destination_account_id: form.destination_account_id,
        category_id: form.category_id,
        contact_id: form.contact_id,
        amount_minor: form.amount_minor,
        transaction_date: tx_date,
        description: form.description,
        notes: form.notes.filter(|s| !s.is_empty()),
        updated_by: user.id,
    })
    .await?;

    Ok(Redirect::back().with("status", "Draft transaksi berhasil diperbarui."))
}

pub async fn export(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let ctx = require_workspace_permission(&user, &session, "reports.export").await?;
    let biz_id = ctx.active_business.id;

    let transactions = Transaction::query()
        .filter(Transaction::business_id.eq(biz_id))
        .order_by(Transaction::transaction_date.desc())
        .get()
        .await?;

    let accounts = Account::query().filter(Account::business_id.eq(biz_id)).get().await?;
    let categories = Category::query().filter(Category::business_id.eq(biz_id)).get().await?;
    let contacts = Contact::query().filter(Contact::business_id.eq(biz_id)).get().await?;

    let mut csv = String::from("Referensi,Tanggal,Tipe,Akun,Tujuan,Kategori,Kontak,Nominal,Mata Uang,Status,Deskripsi\n");
    for t in transactions {
        let row = build_row(t, &accounts, &categories, &contacts);
        let line = format!(
            "{},{},{},{},{},{},{},{},{},{},\"{}\"\n",
            row.reference,
            row.transaction_date,
            row.transaction_type,
            escape_csv(&row.account_name),
            escape_csv(row.destination_account_name.as_deref().unwrap_or("")),
            escape_csv(row.category_name.as_deref().unwrap_or("")),
            escape_csv(row.contact_name.as_deref().unwrap_or("")),
            row.amount_minor,
            row.currency,
            row.status,
            row.description.replace('"', "\"\""),
        );
        csv.push_str(&line);
    }

    Ok(Response::new(csv)
        .with_header("content-type", "text/csv; charset=utf-8")
        .with_header(
            "content-disposition",
            "attachment; filename=\"kasora-transaksi.csv\"",
        ))
}

fn escape_csv(val: &str) -> String {
    if val.contains(',') || val.contains('"') {
        format!("\"{}\"", val.replace('"', "\"\""))
    } else {
        val.to_string()
    }
}

fn build_row(
    t: Transaction,
    accounts: &[Account],
    categories: &[Category],
    contacts: &[Contact],
) -> TransactionRow {
    let account_name = accounts
        .iter()
        .find(|a| a.id == t.account_id)
        .map(|a| a.name.clone())
        .unwrap_or_default();

    let destination_account_name = t.destination_account_id.and_then(|id| {
        accounts.iter().find(|a| a.id == id).map(|a| a.name.clone())
    });

    let category_name = t
        .category_id
        .and_then(|id| categories.iter().find(|c| c.id == id).map(|c| c.name.clone()));

    let contact_name = t
        .contact_id
        .and_then(|id| contacts.iter().find(|c| c.id == id).map(|c| c.name.clone()));

    TransactionRow {
        id: t.id,
        reference: t.reference,
        transaction_type: t.transaction_type,
        account_id: t.account_id,
        account_name,
        destination_account_id: t.destination_account_id,
        destination_account_name,
        category_id: t.category_id,
        category_name,
        contact_id: t.contact_id,
        contact_name,
        amount_minor: t.amount_minor,
        currency: t.currency,
        transaction_date: t.transaction_date.to_string(),
        description: t.description,
        notes: t.notes,
        status: t.status,
    }
}
