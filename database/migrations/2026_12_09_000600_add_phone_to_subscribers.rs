use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("subscribers", |table| {
            table.string("email").nullable().change();
            table.string("phone").nullable().unique();
        })
        .await
}
