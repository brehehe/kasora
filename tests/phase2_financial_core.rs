use app::models::{
    Account, Business, Category, ChartOfAccount, JournalEntry, JournalLine, Transaction, User,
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
async fn opening_balance_income_expense_transfer_and_reversal_keep_ledger_balanced(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let biz = setup_business_for(&app, &owner, "Kasora Studio").await;

    let asset_coa = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(biz.id))
        .filter(ChartOfAccount::code.eq("1102"))
        .first()
        .await
        .unwrap()
        .unwrap();

    // 1. Create Bank BCA with 10_000_000 opening balance
    app.post("/accounts")
        .from("/accounts")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "BCA Operasional",
            "account_type": "bank",
            "chart_of_account_id": asset_coa.id,
            "opening_balance_minor": 10_000_000,
            "opening_balance_date": "2026-12-01",
        }))
        .await
        .assert_redirect_back();

    // Create Kas Tunai with 0 opening balance
    app.post("/accounts")
        .from("/accounts")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "Kas Tunai",
            "account_type": "cash",
            "chart_of_account_id": asset_coa.id,
            "opening_balance_minor": 0,
            "opening_balance_date": "2026-12-01",
        }))
        .await
        .assert_redirect_back();

    let bca = Account::query()
        .filter(Account::business_id.eq(biz.id))
        .filter(Account::name.eq("BCA Operasional"))
        .first()
        .await
        .unwrap()
        .unwrap();
    let kas = Account::query()
        .filter(Account::business_id.eq(biz.id))
        .filter(Account::name.eq("Kas Tunai"))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(bca.current_balance_minor, 10_000_000);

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

    // 2. Post Income +5_000_000 (with idempotency key)
    for _ in 0..2 {
        app.post("/transactions")
            .acting_as(&owner)
            .json(serde_json::json!({
                "transaction_type": "income",
                "account_id": bca.id,
                "category_id": income_cat.id,
                "amount_minor": 5_000_000,
                "transaction_date": "2026-12-02",
                "description": "Pembayaran Proyek Website",
                "idempotency_key": "idem-income-1",
                "post_now": true,
            }))
            .await
            .assert_redirect_to("/transactions");
    }

    // Idempotency ensures only 1 income transaction was created
    let income_count = Transaction::query()
        .filter(Transaction::business_id.eq(biz.id))
        .filter(Transaction::idempotency_key.eq("idem-income-1"))
        .count()
        .await
        .unwrap();
    assert_eq!(income_count, 1);

    // 3. Post Expense -1_500_000
    app.post("/transactions")
        .acting_as(&owner)
        .json(serde_json::json!({
            "transaction_type": "expense",
            "account_id": bca.id,
            "category_id": expense_cat.id,
            "amount_minor": 1_500_000,
            "transaction_date": "2026-12-02",
            "description": "Sewa Server",
            "post_now": true,
        }))
        .await
        .assert_redirect_to("/transactions");

    // 4. Post Transfer 2_000_000 from BCA -> Kas
    app.post("/transactions")
        .acting_as(&owner)
        .json(serde_json::json!({
            "transaction_type": "transfer",
            "account_id": bca.id,
            "destination_account_id": kas.id,
            "amount_minor": 2_000_000,
            "transaction_date": "2026-12-02",
            "description": "Tarik Tunai Kas Kecil",
            "post_now": true,
        }))
        .await
        .assert_redirect_to("/transactions");

    let bca_after = Account::find(bca.id).await.unwrap().unwrap();
    let kas_after = Account::find(kas.id).await.unwrap().unwrap();
    // 10_000_000 + 5_000_000 - 1_500_000 - 2_000_000 = 11_500_000
    assert_eq!(bca_after.current_balance_minor, 11_500_000);
    assert_eq!(kas_after.current_balance_minor, 2_000_000);

    // 5. Reverse the Expense transaction
    let expense_tx = Transaction::query()
        .filter(Transaction::business_id.eq(biz.id))
        .filter(Transaction::transaction_type.eq("expense"))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.post(&format!("/transactions/{}/reverse", expense_tx.id))
        .from(&format!("/transactions/{}", expense_tx.id))
        .acting_as(&owner)
        .await
        .assert_redirect_back();

    let bca_reversed = Account::find(bca.id).await.unwrap().unwrap();
    assert_eq!(bca_reversed.current_balance_minor, 13_000_000);

    // 6. Every JournalEntry in this business must balance (debit == credit)
    let entries = JournalEntry::query()
        .filter(JournalEntry::business_id.eq(biz.id))
        .get()
        .await
        .unwrap();
    assert_eq!(entries.len(), 5); // 1 opening_balance + 3 transactions + 1 reversal

    for entry in entries {
        let lines = JournalLine::query()
            .filter(JournalLine::journal_entry_id.eq(entry.id))
            .get()
            .await
            .unwrap();
        let total_debit: i64 = lines.iter().map(|l| l.debit_minor).sum();
        let total_credit: i64 = lines.iter().map(|l| l.credit_minor).sum();
        assert_eq!(total_debit, total_credit);
        assert!(total_debit > 0);
    }
}

#[laravel::test]
async fn staff_cannot_post_and_cross_tenant_transactions_are_isolated(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let staff = User::factory().create().await.unwrap();
    let outsider = User::factory().create().await.unwrap();

    let biz = setup_business_for(&app, &owner, "Bisnis Utama").await;
    let _biz_outsider = setup_business_for(&app, &outsider, "Bisnis Luar").await;

    app.post("/settings/team/invite")
        .from("/settings/team")
        .acting_as(&owner)
        .json(serde_json::json!({
            "email": staff.email,
            "role_name": "staff",
        }))
        .await
        .assert_redirect_back();

    let asset_coa = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(biz.id))
        .filter(ChartOfAccount::code.eq("1101"))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.post("/accounts")
        .from("/accounts")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "Kas Utama",
            "account_type": "cash",
            "chart_of_account_id": asset_coa.id,
            "opening_balance_minor": 1_000_000,
            "opening_balance_date": "2026-12-01",
        }))
        .await
        .assert_redirect_back();

    let account = Account::query()
        .filter(Account::business_id.eq(biz.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    let cat = Category::query()
        .filter(Category::business_id.eq(biz.id))
        .filter(Category::kind.eq("expense"))
        .first()
        .await
        .unwrap()
        .unwrap();

    // Staff cannot post_now directly
    app.post("/transactions")
        .acting_as(&staff)
        .json(serde_json::json!({
            "transaction_type": "expense",
            "account_id": account.id,
            "category_id": cat.id,
            "amount_minor": 50_000,
            "transaction_date": "2026-12-02",
            "description": "ATK",
            "post_now": true,
        }))
        .await
        .assert_forbidden();

    // Staff CAN save as draft
    app.post("/transactions")
        .acting_as(&staff)
        .json(serde_json::json!({
            "transaction_type": "expense",
            "account_id": account.id,
            "category_id": cat.id,
            "amount_minor": 50_000,
            "transaction_date": "2026-12-02",
            "description": "ATK",
            "post_now": false,
        }))
        .await
        .assert_redirect_to("/transactions");

    let tx = Transaction::query()
        .filter(Transaction::business_id.eq(biz.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    // Staff cannot post the draft
    app.post(&format!("/transactions/{}/post", tx.id))
        .acting_as(&staff)
        .await
        .assert_forbidden();

    // Outsider cannot view Bisnis Utama's transaction or export its CSV
    app.get(&format!("/transactions/{}", tx.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    // Staff cannot export CSV (lacks reports.export)
    app.get("/transactions/export")
        .acting_as(&staff)
        .await
        .assert_forbidden();
}
