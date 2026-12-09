use app::models::{Incident, Membership, Role, Team, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_console_searches_incidents(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = User::factory().create().await?;

    Membership::factory()
        .for_team(team.id)
        .for_user(user.id)
        .state(|membership, _| membership.role(Role::Owner))
        .create()
        .await?;

    Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Database latency after failover"))
        .create()
        .await?;

    Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("CDN cache miss"))
        .create()
        .await?;

    app.get("/app/search?q=database")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Search/Index")
        .equals("query", "database")
        .has_count("results", 1)
        .first("results", |result| {
            result.equals("title", "Database latency after failover").etc()
        });

    Ok(())
}
