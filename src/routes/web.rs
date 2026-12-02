use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    accounting, accounts, auth, billing, bills, budgets, categories, contacts, dashboard,
    insights, invoices, onboarding, passwords, reconciliation, recurring_transactions, reports,
    settings, transaction_approvals, transaction_attachments, transaction_postings,
    transaction_reversals, transactions, verification, welcome, workspace_switches,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
        route.get("/forgot-password", passwords::show_forgot_password);
        route.post("/forgot-password", passwords::send_reset_link);
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route.post("/reset-password", passwords::reset_password);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        route.get("/verify-email", verification::notice);
        route
            .post("/verify-email", verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/onboarding", onboarding::show);
        route.post("/onboarding", onboarding::store);

        route.get("/dashboard", dashboard::show);
        route.post("/workspace-switches", workspace_switches::store);

        route.get("/accounts", accounts::index);
        route.post("/accounts", accounts::store);
        route.patch("/accounts/{account_id}", accounts::update);
        route.delete("/accounts/{account_id}", accounts::destroy);

        route.get("/categories", categories::index);
        route.post("/categories", categories::store);
        route.delete("/categories/{category_id}", categories::destroy);

        route.get("/contacts", contacts::index);
        route.post("/contacts", contacts::store);
        route.get("/contacts/{contact_id}", contacts::show);
        route.delete("/contacts/{contact_id}", contacts::destroy);

        route.get("/transactions", transactions::index);
        route.post("/transactions", transactions::store);
        route.get("/transactions/export", transactions::export);
        route.get("/transactions/{transaction_id}", transactions::show);
        route.patch("/transactions/{transaction_id}", transactions::update);
        route.post("/transactions/{transaction_id}/post", transaction_postings::store);
        route.post("/transactions/{transaction_id}/reverse", transaction_reversals::store);
        route.post("/transactions/{transaction_id}/submit", transaction_approvals::submit);
        route.post("/transactions/{transaction_id}/approve", transaction_approvals::approve);
        route.post("/transactions/{transaction_id}/reject", transaction_approvals::reject);
        route.post("/transactions/{transaction_id}/attachments", transaction_attachments::store);
        route.get("/attachments/{attachment_id}", transaction_attachments::show);
        route.delete("/attachments/{attachment_id}", transaction_attachments::destroy);

        route.get("/budgets", budgets::index);
        route.post("/budgets", budgets::store);
        route.delete("/budgets/{budget_id}", budgets::destroy);

        route.get("/reports", reports::index);
        route.get("/reports/export", reports::export);

        route.get("/invoices", invoices::index);
        route.post("/invoices", invoices::store);
        route.post("/invoices/{invoice_id}/pay", invoices::pay);

        route.get("/bills", bills::index);
        route.post("/bills", bills::store);
        route.post("/bills/{bill_id}/pay", bills::pay);

        route.get("/recurring", recurring_transactions::index);
        route.post("/recurring", recurring_transactions::store);
        route.post("/recurring/{recurring_id}/run", recurring_transactions::run_now);
        route.post("/recurring/{recurring_id}/toggle", recurring_transactions::toggle);

        route.get("/accounting", accounting::index);
        route.post("/accounting/periods/close", accounting::close_period);

        route.get("/reconciliation", reconciliation::index);
        route.post("/reconciliation/import", reconciliation::import_csv);
        route.post("/reconciliation/match", reconciliation::auto_match);

        route.get("/insights", insights::index);

        route.get("/settings/billing", billing::index);
        route.post("/settings/billing/plan", billing::change_plan);

        route.get("/settings/profile", settings::profile);
        route.patch("/settings/profile", settings::update_profile);
        route.patch("/settings/password", settings::update_password);

        route.get("/settings/business", settings::business);
        route.patch("/settings/business", settings::update_business);

        route.get("/settings/team", settings::team);
        route.post("/settings/team/invite", settings::invite_member);
        route.patch("/settings/team/{member_id}/role", settings::update_member_role);
        route.delete("/settings/team/{member_id}", settings::remove_member);
    });

    route.fallback(async || laravel::abort(404));
}
