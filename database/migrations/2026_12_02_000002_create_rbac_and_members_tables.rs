use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.foreign_id("business_id").nullable().constrained().cascade_on_delete();
            table.string("name");
            table.string("label");
            table.boolean("is_system").default(true);
            table.timestamps();

            table.unique(["business_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("key").unique();
            table.string("description");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("role_permissions", |table| {
            table.id();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.foreign_id("permission_id").constrained().cascade_on_delete();

            table.unique(["role_id", "permission_id"]);
        })
        .await?;

    tx.schema()
        .create("business_members", |table| {
            table.id();
            table.foreign_id("business_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.string("invited_email").nullable();
            table.foreign_id("role_id").constrained();
            table.string("status").default("active");
            table.string("invitation_token").nullable().index();
            table.timestamp("joined_at").nullable();
            table.timestamps();

            table.index(["business_id", "user_id"]);
            table.index(["business_id", "status"]);
        })
        .await
}
