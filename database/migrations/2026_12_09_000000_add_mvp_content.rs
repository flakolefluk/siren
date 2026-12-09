use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("teams", |table| {
            table.string("accent_color").default("#2563eb");
            table.string("logo_url").nullable();
            table.string("support_url").nullable();
        })
        .await?;

    tx.schema()
        .alter("incident_updates", |table| {
            table.boolean("is_internal").default(false);
            table.boolean("notify_subscribers").default(true);
        })
        .await?;

    tx.schema()
        .create("audit_events", |table| {
            table.id();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table
                .foreign_id("actor_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("action");
            table.string("subject_type");
            table.foreign_id("subject_id");
            table.text("metadata").nullable();
            table.timestamp("created_at");

            table.index(["team_id", "created_at"]);
            table.index(["subject_type", "subject_id"]);
        })
        .await
}
