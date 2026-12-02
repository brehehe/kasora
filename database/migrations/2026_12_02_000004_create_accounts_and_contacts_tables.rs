use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("accounts", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("chart_of_account_id").constrained();
            table.string("name");
            table.string("account_type");
            table.string("currency").length(3).default("IDR");
            table.big_integer("opening_balance_minor").default(0);
            table.date("opening_balance_date");
            table.big_integer("current_balance_minor").default(0);
            table.string("account_number").nullable();
            table.string("institution_name").nullable();
            table.text("description").nullable();
            table.string("status").default("active");
            table.timestamp("archived_at").nullable();
            table.timestamps();

            table.index(["business_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("contacts", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.string("contact_type");
            table.string("name");
            table.string("email").nullable();
            table.string("phone").nullable();
            table.string("company").nullable();
            table.text("address").nullable();
            table.text("notes").nullable();
            table.timestamp("archived_at").nullable();
            table.timestamps();

            table.index(["business_id", "contact_type", "name"]);
        })
        .await
}
