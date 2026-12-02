use app::actions::expansion::build_formal_accounting_reports;
use app::models::{
    Account, Bill, Business, Category, ChartOfAccount, Contact, Invoice, RecurringTransaction, User,
};
use laravel::testing::prelude::*;

async fn setup_business_for(app: &Application, user: &User, name: &str) -> Business {
    app.post("/onboarding")
        .acting_as(user)
        .json(serde_json::json!({
            "name": name,
            "business_type": "PT / CV",
            "industry": "Digital Agency",
            "currency": "IDR",
            "timezone": "Asia/Jakarta",
        }))
        .await
        .assert_redirect_to("/dashboard");

    Business::query()
        .filter(Business::owner_id.eq(user.id))
        .filter(Business::name.eq(name))
        .first()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn invoices_bills_recurring_formal_reports_and_period_close_work_end_to_end(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let biz = setup_business_for(&app, &owner, "Studio Fase 4").await;

    let asset_coa = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(biz.id))
        .filter(ChartOfAccount::code.eq("1102"))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.post("/accounts")
        .from("/accounts")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "Bank Utama",
            "account_type": "bank",
            "chart_of_account_id": asset_coa.id,
            "opening_balance_minor": 5_000_000,
            "opening_balance_date": "2026-12-01",
        }))
        .await
        .assert_redirect_back();

    app.post("/contacts")
        .from("/contacts")
        .acting_as(&owner)
        .json(serde_json::json!({
            "contact_type": "customer",
            "name": "PT Klien Satu",
        }))
        .await
        .assert_redirect_back();

    app.post("/contacts")
        .from("/contacts")
        .acting_as(&owner)
        .json(serde_json::json!({
            "contact_type": "supplier",
            "name": "Vendor Cloud",
        }))
        .await
        .assert_redirect_back();

    let account = Account::query()
        .filter(Account::business_id.eq(biz.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    let customer = Contact::query()
        .filter(Contact::business_id.eq(biz.id))
        .filter(Contact::contact_type.eq("customer"))
        .first()
        .await
        .unwrap()
        .unwrap();
    let supplier = Contact::query()
        .filter(Contact::business_id.eq(biz.id))
        .filter(Contact::contact_type.eq("supplier"))
        .first()
        .await
        .unwrap()
        .unwrap();
    let income_cat = Category::query()
        .filter(Category::business_id.eq(biz.id))
        .filter(Category::kind.eq("income"))
        .first()
        .await
        .unwrap()
        .unwrap();
    let expense_cat = Category::query()
        .filter(Category::business_id.eq(biz.id))
        .filter(Category::kind.eq("expense"))
        .first()
        .await
        .unwrap()
        .unwrap();

    // 1. Invoice creation + partial & full payment
    app.post("/invoices")
        .from("/invoices")
        .acting_as(&owner)
        .json(serde_json::json!({
            "contact_id": customer.id,
            "issue_date": "2026-12-01",
            "due_date": "2026-12-15",
            "description": "Jasa Desain",
            "category_id": income_cat.id,
            "quantity": 1,
            "unit_price_minor": 3_000_000,
        }))
        .await
        .assert_redirect_back();

    let inv = Invoice::query()
        .filter(Invoice::business_id.eq(biz.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(inv.total_minor, 3_000_000);

    app.post(&format!("/invoices/{}/pay", inv.id))
        .from("/invoices")
        .acting_as(&owner)
        .json(serde_json::json!({
            "account_id": account.id,
            "amount_minor": 1_000_000,
            "payment_date": "2026-12-02",
        }))
        .await
        .assert_redirect_back();

    let inv_partial = Invoice::find(inv.id).await.unwrap().unwrap();
    assert_eq!(inv_partial.status, "partial");
    assert_eq!(inv_partial.paid_minor, 1_000_000);

    // 2. Bill creation + full payment
    app.post("/bills")
        .from("/bills")
        .acting_as(&owner)
        .json(serde_json::json!({
            "contact_id": supplier.id,
            "issue_date": "2026-12-01",
            "due_date": "2026-12-10",
            "description": "Hosting",
            "category_id": expense_cat.id,
            "quantity": 1,
            "unit_price_minor": 500_000,
        }))
        .await
        .assert_redirect_back();

    let bill = Bill::query()
        .filter(Bill::business_id.eq(biz.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.post(&format!("/bills/{}/pay", bill.id))
        .from("/bills")
        .acting_as(&owner)
        .json(serde_json::json!({
            "account_id": account.id,
            "amount_minor": 500_000,
            "payment_date": "2026-12-03",
        }))
        .await
        .assert_redirect_back();

    let bill_paid = Bill::find(bill.id).await.unwrap().unwrap();
    assert_eq!(bill_paid.status, "paid");

    // 3. Recurring transaction + run_now
    app.post("/recurring")
        .from("/recurring")
        .acting_as(&owner)
        .json(serde_json::json!({
            "transaction_type": "expense",
            "account_id": account.id,
            "category_id": expense_cat.id,
            "amount_minor": 200_000,
            "description": "Internet Kantor",
            "frequency": "monthly",
            "next_run_date": "2026-12-04",
        }))
        .await
        .assert_redirect_back();

    let rec = RecurringTransaction::query()
        .filter(RecurringTransaction::business_id.eq(biz.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.post(&format!("/recurring/{}/run", rec.id))
        .from("/recurring")
        .acting_as(&owner)
        .await
        .assert_redirect_back();

    let rec_after = RecurringTransaction::find(rec.id).await.unwrap().unwrap();
    assert_eq!(rec_after.next_run_date.to_string(), "2027-01-04");

    // 4. Formal Accounting Reports reconcile (Trial Balance debit == credit)
    let formal = build_formal_accounting_reports(biz.id).await.unwrap();
    assert_eq!(formal.trial_total_debit_minor, formal.trial_total_credit_minor);
    assert_eq!(formal.total_revenue_minor, 1_000_000);
    assert_eq!(formal.total_expense_minor, 700_000);
    assert_eq!(formal.net_profit_minor, 300_000);

    // 5. Close period Dec 2026 -> posting inside Dec 2026 is blocked (422)
    app.post("/accounting/periods/close")
        .from("/accounting")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "Desember 2026",
            "start_date": "2026-12-01",
            "end_date": "2026-12-31",
        }))
        .await
        .assert_redirect_back();

    app.post("/transactions")
        .acting_as(&owner)
        .json(serde_json::json!({
            "transaction_type": "expense",
            "account_id": account.id,
            "category_id": expense_cat.id,
            "amount_minor": 100_000,
            "transaction_date": "2026-12-20",
            "description": "Transaksi di periode tertutup",
            "post_now": true,
        }))
        .await
        .assert_unprocessable();
}
