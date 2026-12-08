use app::actions;
use app::events::IncidentUpdated;
use app::models::{Incident, IncidentStatus, Team};
use laravel::broadcast;
use laravel::testing::prelude::*;

#[laravel::test]
async fn publishing_an_update_broadcasts_to_the_public_status_page(_app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();

    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    actions::incidents::publish_update(
        incident.clone(),
        IncidentStatus::Identified,
        "We found the cause.".to_owned(),
    )
    .await?;

    let channel = format!("status-page.{}", team.id);

    broadcasts.assert_broadcasted_where::<IncidentUpdated>(|event| {
        event.channels.iter().any(|name| name == &channel)
            && event.payload["incident_id"].as_i64() == Some(incident.id)
            && event.payload["status"] == "identified"
    });

    Ok(())
}
