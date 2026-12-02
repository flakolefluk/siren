use app::models::{Incident, Team};
use laravel::testing::prelude::*;

#[laravel::test]
async fn incidents_can_be_searched_by_keyword_and_meaning(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;

    let database = Incident::factory()
        .for_team(team.id)
        .state(|incident, _| {
            incident
                .title("Database latency")
                .summary("The primary database connection pool is saturated")
        })
        .create()
        .await?;

    Incident::factory()
        .for_team(team.id)
        .state(|incident, _| {
            incident
                .title("CDN cache miss")
                .summary("Static assets are missing from the edge cache")
        })
        .create()
        .await?;

    let keyword = Incident::search("database").get().await?;
    assert!(keyword.iter().any(|incident| incident.id == database.id));

    let semantic = Incident::search("database latency").semantic().get().await?;
    assert!(semantic.iter().any(|incident| incident.id == database.id));

    let hybrid = Incident::search("database").hybrid().get().await?;
    assert!(hybrid.iter().any(|incident| incident.id == database.id));

    Ok(())
}

#[laravel::test]
async fn search_results_can_be_scoped_to_one_team(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let other_team = Team::factory().create().await?;

    let own = Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Database latency"))
        .create()
        .await?;

    Incident::factory()
        .for_team(other_team.id)
        .state(|incident, _| incident.title("Database outage"))
        .create()
        .await?;

    let results = Incident::search("database")
        .filter(Incident::team_id.eq(team.id))
        .get()
        .await?;

    assert!(results.iter().all(|incident| incident.team_id == team.id));
    assert!(results.iter().any(|incident| incident.id == own.id));

    Ok(())
}
