use laravel::db::{Transaction, Driver};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.schema().ensure_vector_extension().await?;
    }

    tx.schema()
        .alter("incidents", |table| {
            table.text("summary").default("");
            table.vector("embedding", 1536).nullable();
            table.vector_index("embedding");
        })
        .await
}
