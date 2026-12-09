use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("postmortems", |table| {
            table.id();
            table
                .foreign_id("incident_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("author_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("status").default("draft");
            table.text("body");
            table.text("html");
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.unique(["incident_id"]);
        })
        .await
}
