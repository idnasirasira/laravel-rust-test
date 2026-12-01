use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("journal_entries", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("notebook_id")
                .nullable()
                .references("notebooks")
                .null_on_delete();
            table.string("title");
            table.text("body");
            table.string("entry_date");
            table.string("location").nullable();
            table.string("mood").nullable();
            table.string("tags").nullable();
            table.boolean("is_pinned").default(false);
            table.timestamps();

            table.index(["user_id", "entry_date"]);
            table.index(["user_id", "notebook_id"]);
        })
        .await
}
