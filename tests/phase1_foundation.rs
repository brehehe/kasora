use app::models::{Business, BusinessMember, Category, ChartOfAccount, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login_from_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn user_can_register_and_onboard_business_with_default_accounting(app: Application) {
    app.post("/register")
        .json(serde_json::json!({
            "name": "Budi Santoso",
            "email": "budi@kasora.id",
            "password": "password123",
            "password_confirmation": "password123",
        }))
        .await
        .assert_redirect_to("/onboarding");

    let registered = User::query()
        .filter(User::email.eq("budi@kasora.id"))
        .first()
        .await
        .unwrap()
        .expect("user should be registered");

    app.post("/onboarding")
        .acting_as(&registered)
        .json(serde_json::json!({
            "name": "Kasora Creative Studio",
            "business_type": "PT / CV",
            "industry": "Digital Agency",
            "currency": "IDR",
            "timezone": "Asia/Jakarta",
        }))
        .await
        .assert_redirect_to("/dashboard");

    app.get("/dashboard").acting_as(&registered).await.assert_ok();

    let business = Business::query()
        .filter(Business::name.eq("Kasora Creative Studio"))
        .first()
        .await
        .unwrap()
        .expect("business should be created");

    let coa_count = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(business.id))
        .count()
        .await
        .unwrap();
    assert_eq!(coa_count, 10);

    let category_count = Category::query()
        .filter(Category::business_id.eq(business.id))
        .count()
        .await
        .unwrap();
    assert_eq!(category_count, 6);
}

#[laravel::test]
async fn tenant_isolation_prevents_switching_to_another_users_workspace(app: Application) {
    let owner_a = User::factory().create().await.unwrap();
    let owner_b = User::factory().create().await.unwrap();

    app.post("/onboarding")
        .acting_as(&owner_b)
        .json(serde_json::json!({
            "name": "Bisnis B",
            "business_type": "PT / CV",
            "industry": "Ritel",
            "currency": "IDR",
            "timezone": "Asia/Jakarta",
        }))
        .await
        .assert_redirect_to("/dashboard");

    let biz_b = Business::query()
        .filter(Business::owner_id.eq(owner_b.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.post("/workspace-switches")
        .acting_as(&owner_a)
        .json(serde_json::json!({
            "business_id": biz_b.id,
        }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn viewer_cannot_mutate_business_and_last_owner_is_protected(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let viewer = User::factory().create().await.unwrap();

    app.post("/onboarding")
        .acting_as(&owner)
        .json(serde_json::json!({
            "name": "Studio Maju",
            "business_type": "UMKM / Perorangan",
            "industry": "Jasa",
            "currency": "IDR",
            "timezone": "Asia/Jakarta",
        }))
        .await
        .assert_redirect_to("/dashboard");

    app.post("/settings/team/invite")
        .from("/settings/team")
        .acting_as(&owner)
        .json(serde_json::json!({
            "email": viewer.email,
            "role_name": "viewer",
        }))
        .await
        .assert_redirect_back();

    app.patch("/settings/business")
        .acting_as(&viewer)
        .json(serde_json::json!({
            "name": "Hacked Studio",
            "business_type": "PT / CV",
            "industry": "Jasa",
            "timezone": "Asia/Jakarta",
        }))
        .await
        .assert_forbidden();

    app.post("/settings/team/invite")
        .acting_as(&viewer)
        .json(serde_json::json!({
            "email": "someone@example.com",
            "role_name": "admin",
        }))
        .await
        .assert_forbidden();

    let owner_member = BusinessMember::query()
        .filter(BusinessMember::user_id.eq(owner.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.patch(&format!("/settings/team/{}/role", owner_member.id))
        .from("/settings/team")
        .acting_as(&owner)
        .json(serde_json::json!({ "role_name": "admin" }))
        .await
        .assert_redirect_back();

    let reloaded = BusinessMember::find(owner_member.id).await.unwrap().unwrap();
    assert_eq!(reloaded.role_id, owner_member.role_id);

    app.delete(&format!("/settings/team/{}", owner_member.id))
        .from("/settings/team")
        .acting_as(&owner)
        .await
        .assert_redirect_back();

    assert!(BusinessMember::find(owner_member.id).await.unwrap().is_some());
}
