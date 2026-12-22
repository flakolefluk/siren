use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spike_probe_effects", |table| {
            table.id();
            table.string("idempotency_key").unique();
            table.string("label");
            table.timestamp("created_at");
        })
        .await
}
