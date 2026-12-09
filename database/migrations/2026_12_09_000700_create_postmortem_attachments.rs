use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("postmortem_attachments", |table| {
            table.id();
            table
                .foreign_id("postmortem_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("uploaded_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("name");
            table.string("path");
            table.string("content_type").nullable();
            table.big_integer("size");
            table.timestamps();

            table.index(["postmortem_id"]);
        })
        .await
}
