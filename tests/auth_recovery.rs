use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn forgot_password_page_and_reset_link_submission_work(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.get("/forgot-password").await.assert_ok();

    app.post("/forgot-password")
        .from("/forgot-password")
        .json(serde_json::json!({ "email": user.email }))
        .await
        .assert_redirect_back();
}

#[laravel::test]
async fn unverified_user_can_view_and_resend_email_verification(app: Application) {
    let user = User::factory().unverified().create().await.unwrap();

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_ok();

    app.post("/verify-email")
        .from("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_back();
}
