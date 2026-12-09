use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("subscribers", |table| {
            table.string("email").nullable().change();
            table.string("phone").nullable().unique();
        })
        .await
}
