use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("memberships", |table| {
            table.id();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role").default("viewer");
            table.timestamps();

            table.unique(["team_id", "user_id"]);
        })
        .await
}
