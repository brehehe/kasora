use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("budgets", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("period_type").default("monthly");
            table.date("start_date");
            table.date("end_date");
            table.string("status").default("active");
            table.foreign_id("created_by").references("users");
            table.timestamps();

            table.index(["business_id", "status", "start_date", "end_date"]);
        })
        .await?;

    tx.schema()
        .create("budget_items", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("budget_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").constrained();
            table.big_integer("planned_amount_minor");
            table.timestamps();

            table.unique(["budget_id", "category_id"]);
        })
        .await
}
