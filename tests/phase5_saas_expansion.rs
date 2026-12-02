use app::actions::saas::build_advanced_analytics_and_insights;
use app::models::{
    Account, BankStatementLine, Business, Category, ChartOfAccount, SubscriptionPlan, User,
    WorkspaceSubscription,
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
async fn billing_bank_reconciliation_and_insights_work_end_to_end(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let viewer = User::factory().create().await.unwrap();
    let biz = setup_business_for(&app, &owner, "Kasora Scale").await;

    app.post("/settings/team/invite")
        .from("/settings/team")
        .acting_as(&owner)
        .json(serde_json::json!({
            "email": viewer.email,
            "role_name": "viewer",
        }))
        .await
        .assert_redirect_back();

    // 1. Billing: owner can view and upgrade plan; viewer is forbidden
    app.get("/settings/billing").acting_as(&owner).await.assert_ok();

    app.post("/settings/billing/plan")
        .acting_as(&viewer)
        .json(serde_json::json!({ "plan_code": "growth" }))
        .await
        .assert_forbidden();

    app.post("/settings/billing/plan")
        .from("/settings/billing")
        .acting_as(&owner)
        .json(serde_json::json!({ "plan_code": "growth" }))
        .await
        .assert_redirect_back();

    let growth = SubscriptionPlan::query()
        .filter(SubscriptionPlan::code.eq("growth"))
        .first()
        .await
        .unwrap()
        .unwrap();
    let sub = WorkspaceSubscription::query()
        .filter(WorkspaceSubscription::business_id.eq(biz.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(sub.plan_id, growth.id);

    // 2. Bank Reconciliation: create account, post transaction, import CSV, auto-match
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
            "name": "Mandiri Bisnis",
            "account_type": "bank",
            "chart_of_account_id": asset_coa.id,
            "opening_balance_minor": 4_000_000,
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
    let expense_cat = Category::query()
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
            "account_id": account.id,
            "category_id": expense_cat.id,
            "amount_minor": 2_000_000,
            "transaction_date": "2026-12-02",
            "description": "Biaya Cloud",
            "post_now": true,
        }))
        .await
        .assert_redirect_to("/transactions");

    app.post("/reconciliation/import")
        .from("/reconciliation")
        .acting_as(&owner)
        .json(serde_json::json!({
            "account_id": account.id,
            "csv_content": "2026-12-02,Debit Cloud,-2000000\n2026-12-02,Unknown Fee,-50000",
        }))
        .await
        .assert_redirect_back();

    app.post("/reconciliation/match")
        .from("/reconciliation")
        .acting_as(&owner)
        .json(serde_json::json!({ "account_id": account.id }))
        .await
        .assert_redirect_back();

    let matched_count = BankStatementLine::query()
        .filter(BankStatementLine::business_id.eq(biz.id))
        .filter(BankStatementLine::status.eq("matched"))
        .count()
        .await
        .unwrap();
    assert_eq!(matched_count, 1);

    // 3. Advanced Analytics & Insights: liquid balance 2M, burn 2M/mo -> runway 1 month (< 3 critical alert)
    let analytics = build_advanced_analytics_and_insights(biz.id).await.unwrap();
    assert_eq!(analytics.liquid_balance_minor, 2_000_000);
    assert_eq!(analytics.avg_monthly_burn_minor, 2_000_000);
    assert_eq!(analytics.runway_months, Some(1));
    assert!(analytics.insights.iter().any(|i| i.severity == "critical"));

    app.get("/insights").acting_as(&owner).await.assert_ok();
    app.get("/reconciliation").acting_as(&owner).await.assert_ok();
}
