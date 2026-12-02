use app::actions::reports::{build_budgets_summary, build_dashboard_and_report_data};
use app::models::{Account, Business, Category, ChartOfAccount, User};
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
async fn budget_and_report_calculations_reconcile_only_posted_transactions(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let biz = setup_business_for(&app, &owner, "Kasora Creative Studio").await;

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
            "name": "BCA Bisnis",
            "account_type": "bank",
            "chart_of_account_id": asset_coa.id,
            "opening_balance_minor": 10_000_000,
            "opening_balance_date": "2026-12-01",
        }))
        .await
        .assert_redirect_back();

    app.post("/accounts")
        .from("/accounts")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "Kas Kecil",
            "account_type": "cash",
            "chart_of_account_id": asset_coa.id,
            "opening_balance_minor": 0,
            "opening_balance_date": "2026-12-01",
        }))
        .await
        .assert_redirect_back();

    let bca = Account::query()
        .filter(Account::business_id.eq(biz.id))
        .filter(Account::name.eq("BCA Bisnis"))
        .first()
        .await
        .unwrap()
        .unwrap();
    let kas = Account::query()
        .filter(Account::business_id.eq(biz.id))
        .filter(Account::name.eq("Kas Kecil"))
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

    // Create Budget for Dec 2026 (planned 2_000_000)
    app.post("/budgets")
        .from("/budgets")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "Anggaran Desember 2026",
            "period_type": "monthly",
            "start_date": "2026-12-01",
            "end_date": "2026-12-31",
            "allocations": [
                { "category_id": expense_cat.id, "planned_amount_minor": 2_000_000 }
            ],
        }))
        .await
        .assert_redirect_back();

    // Posted income (+4_000_000)
    app.post("/transactions")
        .acting_as(&owner)
        .json(serde_json::json!({
            "transaction_type": "income",
            "account_id": bca.id,
            "category_id": income_cat.id,
            "amount_minor": 4_000_000,
            "transaction_date": "2026-12-05",
            "description": "Retainer Klien",
            "post_now": true,
        }))
        .await
        .assert_redirect_to("/transactions");

    // Posted expense in range (-1_700_000 -> 85% warning)
    app.post("/transactions")
        .acting_as(&owner)
        .json(serde_json::json!({
            "transaction_type": "expense",
            "account_id": bca.id,
            "category_id": expense_cat.id,
            "amount_minor": 1_700_000,
            "transaction_date": "2026-12-10",
            "description": "Cloud Hosting",
            "post_now": true,
        }))
        .await
        .assert_redirect_to("/transactions");

    // Draft expense (must NOT count toward budget or report)
    app.post("/transactions")
        .acting_as(&owner)
        .json(serde_json::json!({
            "transaction_type": "expense",
            "account_id": bca.id,
            "category_id": expense_cat.id,
            "amount_minor": 999_000,
            "transaction_date": "2026-12-11",
            "description": "Draft Belanja",
            "post_now": false,
        }))
        .await
        .assert_redirect_to("/transactions");

    // Transfer 1_000_000 (must NOT count as income or expense)
    app.post("/transactions")
        .acting_as(&owner)
        .json(serde_json::json!({
            "transaction_type": "transfer",
            "account_id": bca.id,
            "destination_account_id": kas.id,
            "amount_minor": 1_000_000,
            "transaction_date": "2026-12-12",
            "description": "Isi Kas Kecil",
            "post_now": true,
        }))
        .await
        .assert_redirect_to("/transactions");

    let budgets = build_budgets_summary(biz.id).await.unwrap();
    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets[0].total_actual_minor, 1_700_000);
    assert_eq!(budgets[0].total_remaining_minor, 300_000);
    assert_eq!(budgets[0].utilization_pct, 85);
    assert_eq!(budgets[0].alert_level, "warning");

    let report = build_dashboard_and_report_data(biz.id, None, None, None, None)
        .await
        .unwrap();
    assert_eq!(report.total_liquid_balance_minor, 12_300_000); // 10M + 4M - 1.7M
    assert_eq!(report.total_inflow_minor, 4_000_000);
    assert_eq!(report.total_outflow_minor, 1_700_000);
    assert_eq!(report.net_cash_flow_minor, 2_300_000);

    app.get("/dashboard").acting_as(&owner).await.assert_ok();
    app.get("/budgets").acting_as(&owner).await.assert_ok();
    app.get("/reports").acting_as(&owner).await.assert_ok();
    app.get("/reports/export").acting_as(&owner).await.assert_ok();
}

#[laravel::test]
async fn viewer_can_view_reports_but_cannot_export_or_write_budgets(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let viewer = User::factory().create().await.unwrap();
    let biz = setup_business_for(&app, &owner, "Studio RBAC").await;

    app.post("/settings/team/invite")
        .from("/settings/team")
        .acting_as(&owner)
        .json(serde_json::json!({
            "email": viewer.email,
            "role_name": "viewer",
        }))
        .await
        .assert_redirect_back();

    let expense_cat = Category::query()
        .filter(Category::business_id.eq(biz.id))
        .filter(Category::kind.eq("expense"))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.get("/reports").acting_as(&viewer).await.assert_ok();
    app.get("/reports/export").acting_as(&viewer).await.assert_forbidden();

    app.post("/budgets")
        .acting_as(&viewer)
        .json(serde_json::json!({
            "name": "Unauthorized Budget",
            "period_type": "monthly",
            "start_date": "2026-12-01",
            "end_date": "2026-12-31",
            "allocations": [
                { "category_id": expense_cat.id, "planned_amount_minor": 100_000 }
            ],
        }))
        .await
        .assert_forbidden();
}
