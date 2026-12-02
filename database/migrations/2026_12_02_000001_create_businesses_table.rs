use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("businesses", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("business_type");
            table.string("industry");
            table.string("currency").length(3).default("IDR");
            table.string("timezone").default("Asia/Jakarta");
            table.string("logo_path").nullable();
            table.foreign_id("owner_id").references("users").cascade_on_delete();
            table.timestamp("archived_at").nullable();
            table.timestamps();
        })
        .await
}
