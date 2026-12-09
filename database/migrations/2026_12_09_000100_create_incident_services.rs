use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("incident_services", |table| {
            table.id();
            table
                .foreign_id("incident_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("service_id").constrained().cascade_on_delete();
            table.string("status").default("degraded");
            table.timestamps();

            table.unique(["incident_id", "service_id"]);
            table.index(["service_id"]);
        })
        .await
}
