use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("attachments", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.string("attachable_type");
            table.big_integer("attachable_id");
            table.string("disk").default("local");
            table.string("storage_path");
            table.string("original_filename");
            table.string("mime_type");
            table.big_integer("size_bytes");
            table.foreign_id("uploaded_by").references("users");
            table.timestamps();

            table.index(["business_id", "attachable_type", "attachable_id"]);
        })
        .await
}
