use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("transactions", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.string("reference");
            table.string("transaction_type");
            table.foreign_id("account_id").constrained();
            table.foreign_id("destination_account_id").nullable().references("accounts");
            table.foreign_id("category_id").nullable().constrained();
            table.foreign_id("contact_id").nullable().constrained();
            table.big_integer("amount_minor");
            table.string("currency").length(3).default("IDR");
            table.date("transaction_date");
            table.string("description");
            table.text("notes").nullable();
            table.string("status").default("draft");
            table.string("idempotency_key").nullable();
            table.timestamp("posted_at").nullable();
            table.timestamp("reversed_at").nullable();
            table.foreign_id("created_by").references("users");
            table.foreign_id("updated_by").references("users");
            table.timestamps();

            table.unique(["business_id", "reference"]);
            table.unique(["business_id", "idempotency_key"]);
            table.index(["business_id", "transaction_date", "status"]);
        })
        .await?;

    tx.schema()
        .create("journal_entries", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.string("entry_number");
            table.string("source_type");
            table.big_integer("source_id").nullable();
            table.foreign_id("reversed_entry_id").nullable().references("journal_entries");
            table.date("posting_date");
            table.string("description");
            table.string("status").default("posted");
            table.foreign_id("created_by").references("users");
            table.timestamps();

            table.unique(["business_id", "entry_number"]);
            table.index(["business_id", "posting_date"]);
        })
        .await?;

    tx.schema()
        .create("journal_lines", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("journal_entry_id").constrained().cascade_on_delete();
            table.foreign_id("chart_of_account_id").constrained();
            table.foreign_id("account_id").nullable().constrained();
            table.big_integer("debit_minor").default(0);
            table.big_integer("credit_minor").default(0);
            table.string("memo").nullable();
            table.timestamps();

            table.index(["business_id", "journal_entry_id"]);
            table.index(["business_id", "chart_of_account_id"]);
        })
        .await?;

    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("actor_id").nullable().references("users");
            table.string("action");
            table.string("subject_type");
            table.big_integer("subject_id");
            table.text("metadata");
            table.string("ip_address").nullable();
            table.timestamps();

            table.index(["business_id", "created_at"]);
        })
        .await
}
