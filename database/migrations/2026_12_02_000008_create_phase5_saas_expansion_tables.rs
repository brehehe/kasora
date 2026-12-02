use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscription_plans", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.big_integer("monthly_price_minor").default(0);
            table.integer("max_members").default(3);
            table.integer("max_accounts").default(3);
            table.text("features_json");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("workspace_subscriptions", |table| {
            table.id();
            table.foreign_id("business_id").unique().constrained().cascade_on_delete();
            table.foreign_id("plan_id").references("subscription_plans");
            table.string("status").default("active");
            table.string("billing_cycle").default("monthly");
            table.date("current_period_start");
            table.date("current_period_end");
            table.string("payment_provider").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("bank_statement_lines", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("account_id").constrained().cascade_on_delete();
            table.date("statement_date");
            table.string("description");
            table.big_integer("amount_minor");
            table.string("reference").nullable();
            table.foreign_id("matched_transaction_id").nullable().references("transactions");
            table.string("status").default("unmatched");
            table.foreign_id("imported_by").references("users");
            table.timestamps();

            table.index(["business_id", "account_id", "status"]);
        })
        .await
}
