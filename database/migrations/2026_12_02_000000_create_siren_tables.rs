use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("services", |table| {
            table.id();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("status").default("operational");
            table.integer("position").default(0);
            table.timestamps();

            table.index(["team_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("incidents", |table| {
            table.id();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("status").default("investigating");
            table.string("impact").default("minor");
            table.timestamp("started_at");
            table.timestamp("resolved_at").nullable();
            table.timestamps();

            table.index(["team_id", "resolved_at", "started_at"]);
        })
        .await?;

    tx.schema()
        .create("incident_updates", |table| {
            table.id();
            table
                .foreign_id("incident_id")
                .constrained()
                .cascade_on_delete();
            table.string("status");
            table.text("body");
            table.timestamp("published_at");
            table.timestamps();

            table.index(["incident_id", "published_at"]);
        })
        .await?;

    tx.schema()
        .create("subscribers", |table| {
            table.id();
            table.string("email").unique();
            table.timestamp("verified_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("subscriptions", |table| {
            table.id();
            table
                .foreign_id("subscriber_id")
                .constrained()
                .cascade_on_delete();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.string("channel").default("email");
            table.timestamp("verified_at").nullable();
            table.timestamps();

            table.unique(["subscriber_id", "team_id", "channel"]);
        })
        .await?;

    tx.schema()
        .create("deliveries", |table| {
            table.id();
            table
                .foreign_id("subscription_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("incident_update_id")
                .constrained()
                .cascade_on_delete();
            table.string("channel").default("email");
            table.string("status").default("pending");
            table.string("idempotency_key").unique();
            table.text("error").nullable();
            table.timestamp("sent_at").nullable();
            table.timestamps();

            table.index(["incident_update_id", "status"]);
        })
        .await
}
