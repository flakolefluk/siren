use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("subscriptions", |table| {
            table
                .foreign_id("service_id")
                .nullable()
                .references("services")
                .null_on_delete();
            table.drop_unique(["subscriber_id", "team_id", "channel"]);
            table.index(["subscriber_id", "team_id", "channel", "service_id"]);
        })
        .await
}
