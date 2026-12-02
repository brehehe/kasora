use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invoices", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("contact_id").constrained();
            table.string("invoice_number");
            table.date("issue_date");
            table.date("due_date");
            table.string("status").default("sent");
            table.string("currency").length(3).default("IDR");
            table.big_integer("subtotal_minor").default(0);
            table.big_integer("total_minor").default(0);
            table.big_integer("paid_minor").default(0);
            table.text("notes").nullable();
            table.foreign_id("created_by").references("users");
            table.timestamps();

            table.unique(["business_id", "invoice_number"]);
            table.index(["business_id", "status", "due_date"]);
        })
        .await?;

    tx.schema()
        .create("invoice_items", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("invoice_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").nullable().constrained();
            table.string("description");
            table.big_integer("quantity").default(1);
            table.big_integer("unit_price_minor");
            table.big_integer("line_total_minor");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("bills", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("contact_id").constrained();
            table.string("bill_number");
            table.date("issue_date");
            table.date("due_date");
            table.string("status").default("approved");
            table.string("currency").length(3).default("IDR");
            table.big_integer("total_minor").default(0);
            table.big_integer("paid_minor").default(0);
            table.text("notes").nullable();
            table.foreign_id("created_by").references("users");
            table.timestamps();

            table.unique(["business_id", "bill_number"]);
            table.index(["business_id", "status", "due_date"]);
        })
        .await?;

    tx.schema()
        .create("bill_items", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("bill_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").nullable().constrained();
            table.string("description");
            table.big_integer("quantity").default(1);
            table.big_integer("unit_price_minor");
            table.big_integer("line_total_minor");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("recurring_transactions", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.string("transaction_type");
            table.foreign_id("account_id").constrained();
            table.foreign_id("destination_account_id").nullable().references("accounts");
            table.foreign_id("category_id").nullable().constrained();
            table.foreign_id("contact_id").nullable().constrained();
            table.big_integer("amount_minor");
            table.string("description");
            table.string("frequency").default("monthly");
            table.date("next_run_date");
            table.string("status").default("active");
            table.foreign_id("created_by").references("users");
            table.timestamps();

            table.index(["business_id", "status", "next_run_date"]);
        })
        .await?;

    tx.schema()
        .create("accounting_periods", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.string("name");
            table.date("start_date");
            table.date("end_date");
            table.string("status").default("open");
            table.foreign_id("closed_by").nullable().references("users");
            table.timestamp("closed_at").nullable();
            table.timestamps();

            table.unique(["business_id", "start_date", "end_date"]);
        })
        .await
}
