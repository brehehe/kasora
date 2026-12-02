use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chart_of_accounts", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.string("code");
            table.string("name");
            table.string("classification");
            table.boolean("is_system").default(true);
            table.timestamp("archived_at").nullable();
            table.timestamps();

            table.unique(["business_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("categories", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("chart_of_account_id").constrained();
            table.string("name");
            table.string("kind");
            table.string("icon").nullable();
            table.string("color").nullable();
            table.boolean("is_default").default(false);
            table.timestamp("archived_at").nullable();
            table.timestamps();

            table.unique(["business_id", "kind", "name"]);
        })
        .await
}
