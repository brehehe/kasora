use app::models::{Account, Business, Category, ChartOfAccount, Transaction, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_submits_transaction_for_approval_and_owner_can_reject_or_approve(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let staff = User::factory().create().await.unwrap();

    app.post("/onboarding")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "Approval Studio",
            "business_type": "PT / CV",
            "industry": "Jasa",
            "currency": "IDR",
            "timezone": "Asia/Jakarta",
        }))
        .await
        .assert_redirect_to("/dashboard");

    let biz = Business::query()
        .filter(Business::owner_id.eq(owner.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.post("/settings/team/invite")
        .from("/settings/team")
        .acting_as(&owner)
        .json(serde_json::json!({
            "email": staff.email,
            "role_name": "staff",
        }))
        .await
        .assert_redirect_back();

    let coa = ChartOfAccount::query()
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
            "name": "Kas Studio",
            "account_type": "cash",
            "chart_of_account_id": coa.id,
            "opening_balance_minor": 1_000_000,
        }))
        .await
        .assert_redirect_back();

    let acc = Account::query().filter(Account::business_id.eq(biz.id)).first().await.unwrap().unwrap();
    let cat = Category::query()
        .filter(Category::business_id.eq(biz.id))
        .filter(Category::kind.eq("expense"))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.post("/transactions")
        .acting_as(&staff)
        .json(serde_json::json!({
            "transaction_type": "expense",
            "account_id": acc.id,
            "category_id": cat.id,
            "amount_minor": 250_000,
            "transaction_date": "2026-12-02",
            "description": "Pembelian Kertas",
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

    app.post(&format!("/transactions/{}/submit", tx.id))
        .from(&format!("/transactions/{}", tx.id))
        .acting_as(&staff)
        .await
        .assert_redirect_back();

    assert_eq!(Transaction::find(tx.id).await.unwrap().unwrap().status, "pending_approval");

    app.post(&format!("/transactions/{}/approve", tx.id))
        .acting_as(&staff)
        .await
        .assert_forbidden();

    app.post(&format!("/transactions/{}/reject", tx.id))
        .from(&format!("/transactions/{}", tx.id))
        .acting_as(&owner)
        .await
        .assert_redirect_back();

    assert_eq!(Transaction::find(tx.id).await.unwrap().unwrap().status, "draft");

    app.post(&format!("/transactions/{}/submit", tx.id))
        .from(&format!("/transactions/{}", tx.id))
        .acting_as(&staff)
        .await
        .assert_redirect_back();

    app.post(&format!("/transactions/{}/approve", tx.id))
        .from(&format!("/transactions/{}", tx.id))
        .acting_as(&owner)
        .await
        .assert_redirect_back();

    assert_eq!(Transaction::find(tx.id).await.unwrap().unwrap().status, "posted");
    assert_eq!(Account::find(acc.id).await.unwrap().unwrap().current_balance_minor, 750_000);
}
