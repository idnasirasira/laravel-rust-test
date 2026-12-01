use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notebooks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("description").nullable();
            table.string("accent").default("terracotta");
            table.timestamps();

            table.index(["user_id", "name"]);
        })
        .await
}
