use laravel::db::seeder;
use laravel::model::create;
use laravel::time::civil::Date;

use crate::actions::expansion::{LineItemInput, create_invoice_with_items};
use crate::actions::ledger::{
    NewAccountData, NewTransactionData, create_account_with_opening_balance, create_transaction,
};
use crate::actions::workspaces::create_business_for_user;
use crate::models::{Budget, BudgetItem, Category, ChartOfAccount, Contact, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if User::query()
        .filter(User::email.eq("demo@kasora.id"))
        .exists()
        .await?
    {
        return Ok(());
    }

    let user = create!(User::factory() {
        name: "Raka Pratama",
        email: "demo@kasora.id",
    })
    .await?;

    let biz = create_business_for_user(
        &user,
        "Kasora Creative Studio".to_string(),
        "PT / CV".to_string(),
        "Digital Agency".to_string(),
        "IDR".to_string(),
        "Asia/Jakarta".to_string(),
    )
    .await?;

    let bank_coa = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(biz.id))
        .filter(ChartOfAccount::code.eq("1102"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("bank coa missing"))?;

    let cash_coa = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(biz.id))
        .filter(ChartOfAccount::code.eq("1101"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("cash coa missing"))?;

    let opening_date: Date = "2026-12-01".parse().unwrap();

    let bca = create_account_with_opening_balance(NewAccountData {
        business_id: biz.id,
        chart_of_account_id: bank_coa.id,
        name: "BCA Bisnis".to_string(),
        account_type: "bank".to_string(),
        currency: "IDR".to_string(),
        opening_balance_minor: 25_000_000,
        opening_balance_date: opening_date,
        account_number: Some("8820192831".to_string()),
        institution_name: Some("Bank Central Asia".to_string()),
        description: Some("Rekening operasional utama".to_string()),
        actor_id: user.id,
    })
    .await?;

    let kas = create_account_with_opening_balance(NewAccountData {
        business_id: biz.id,
        chart_of_account_id: cash_coa.id,
        name: "Kas Kecil".to_string(),
        account_type: "cash".to_string(),
        currency: "IDR".to_string(),
        opening_balance_minor: 2_500_000,
        opening_balance_date: opening_date,
        account_number: None,
        institution_name: None,
        description: Some("Kas tunai harian".to_string()),
        actor_id: user.id,
    })
    .await?;

    let customer = create!(Contact {
        business_id: biz.id,
        contact_type: "customer".to_string(),
        name: "PT Nusantara Digital".to_string(),
        email: Some("finance@nusantaradigital.id".to_string()),
        phone: Some("021-5551234".to_string()),
        company: Some("PT Nusantara Digital".to_string()),
        address: Some("Jakarta Selatan".to_string()),
        notes: None::<String>,
    })
    .await?;

    let supplier = create!(Contact {
        business_id: biz.id,
        contact_type: "supplier".to_string(),
        name: "CloudHost Indonesia".to_string(),
        email: Some("billing@cloudhost.id".to_string()),
        phone: None::<String>,
        company: Some("PT CloudHost Indonesia".to_string()),
        address: None::<String>,
        notes: None::<String>,
    })
    .await?;

    let income_cat = Category::query()
        .filter(Category::business_id.eq(biz.id))
        .filter(Category::kind.eq("income"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("income category missing"))?;

    let expense_cat = Category::query()
        .filter(Category::business_id.eq(biz.id))
        .filter(Category::kind.eq("expense"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("expense category missing"))?;

    create_transaction(
        NewTransactionData {
            business_id: biz.id,
            transaction_type: "income".to_string(),
            account_id: bca.id,
            destination_account_id: None,
            category_id: Some(income_cat.id),
            contact_id: Some(customer.id),
            amount_minor: 15_000_000,
            currency: "IDR".to_string(),
            transaction_date: "2026-12-02".parse().unwrap(),
            description: "Termin 1 Proyek Website Korporat".to_string(),
            notes: None,
            idempotency_key: Some("seed-inc-1".to_string()),
            actor_id: user.id,
        },
        true,
    )
    .await?;

    create_transaction(
        NewTransactionData {
            business_id: biz.id,
            transaction_type: "expense".to_string(),
            account_id: bca.id,
            destination_account_id: None,
            category_id: Some(expense_cat.id),
            contact_id: Some(supplier.id),
            amount_minor: 3_500_000,
            currency: "IDR".to_string(),
            transaction_date: "2026-12-02".parse().unwrap(),
            description: "Infrastruktur Cloud & Domain".to_string(),
            notes: None,
            idempotency_key: Some("seed-exp-1".to_string()),
            actor_id: user.id,
        },
        true,
    )
    .await?;

    create_transaction(
        NewTransactionData {
            business_id: biz.id,
            transaction_type: "transfer".to_string(),
            account_id: bca.id,
            destination_account_id: Some(kas.id),
            category_id: None,
            contact_id: None,
            amount_minor: 2_000_000,
            currency: "IDR".to_string(),
            transaction_date: "2026-12-02".parse().unwrap(),
            description: "Pengisian Kas Kecil Studio".to_string(),
            notes: None,
            idempotency_key: Some("seed-trf-1".to_string()),
            actor_id: user.id,
        },
        true,
    )
    .await?;

    let budget = create!(Budget {
        business_id: biz.id,
        name: "Anggaran Operasional Desember 2026".to_string(),
        period_type: "monthly".to_string(),
        start_date: "2026-12-01".parse::<Date>().unwrap(),
        end_date: "2026-12-31".parse::<Date>().unwrap(),
        status: "active".to_string(),
        created_by: user.id,
    })
    .await?;

    create!(BudgetItem {
        business_id: biz.id,
        budget_id: budget.id,
        category_id: expense_cat.id,
        planned_amount_minor: 5_000_000,
    })
    .await?;

    create_invoice_with_items(
        biz.id,
        customer.id,
        "2026-12-02".parse().unwrap(),
        "2026-12-16".parse().unwrap(),
        "IDR".to_string(),
        Some("Pelunasan desain & development".to_string()),
        vec![LineItemInput {
            category_id: Some(income_cat.id),
            description: "Termin 2 Pengembangan Aplikasi Web".to_string(),
            quantity: 1,
            unit_price_minor: 10_000_000,
        }],
        user.id,
    )
    .await?;

    Ok(())
}
