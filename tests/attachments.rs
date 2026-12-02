use app::models::{Account, Attachment, Business, Category, ChartOfAccount, Transaction, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn attachments_require_same_tenant_for_download_and_deletion(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let outsider = User::factory().create().await.unwrap();

    app.post("/onboarding")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "Owner Biz",
            "business_type": "PT / CV",
            "industry": "Jasa",
            "currency": "IDR",
            "timezone": "Asia/Jakarta",
        }))
        .await
        .assert_redirect_to("/dashboard");

    app.post("/onboarding")
        .acting_as(&outsider)
        .json(serde_json::json!({
            "name": "Outsider Biz",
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
            "name": "Kas",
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
        .acting_as(&owner)
        .json(serde_json::json!({
            "transaction_type": "expense",
            "account_id": acc.id,
            "category_id": cat.id,
            "amount_minor": 100_000,
            "transaction_date": "2026-12-02",
            "description": "Struk Belanja",
            "post_now": true,
        }))
        .await
        .assert_redirect_to("/transactions");

    let tx = Transaction::query()
        .filter(Transaction::business_id.eq(biz.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.post(&format!("/transactions/{}/attachments", tx.id))
        .from(&format!("/transactions/{}", tx.id))
        .acting_as(&owner)
        .attach(
            "file",
            laravel::http::client::Attachment::fake_image("receipt.png", 100, 100),
        )
        .await
        .assert_redirect_back();

    let att = Attachment::query()
        .filter(Attachment::business_id.eq(biz.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.get(&format!("/attachments/{}", att.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    app.get(&format!("/attachments/{}", att.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    app.delete(&format!("/attachments/{}", att.id))
        .from(&format!("/transactions/{}", tx.id))
        .acting_as(&owner)
        .await
        .assert_redirect_back();

    assert!(Attachment::find(att.id).await.unwrap().is_none());
}
