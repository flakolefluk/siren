use app::actions;
use app::models::{Channel, Delivery, DeliveryStatus, Incident, IncidentStatus, Subscriber, Subscription, Team};
use app::workflows::IncidentUpdateFanOut;
use laravel::testing::prelude::*;

#[laravel::test]
async fn publishing_an_update_fans_out_to_verified_subscribers(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    for email in ["oncall@example.com", "support@example.com", "customer@example.com"] {
        let subscriber = Subscriber::factory()
            .state(move |subscriber, _| subscriber.email(email))
            .create()
            .await?;

        Subscription::factory()
            .for_team(team.id)
            .for_subscriber(subscriber.id)
            .create()
            .await?;
    }

    let update = actions::incidents::publish_update(
        incident,
        IncidentStatus::Identified,
        "We traced the latency to a saturated connection pool.".to_owned(),
    )
    .await?;

    let deliveries = Delivery::query()
        .filter(Delivery::incident_update_id.eq(update.id))
        .order_by(Delivery::id.asc())
        .get()
        .await?;

    assert_eq!(deliveries.len(), 3);
    assert!(
        deliveries
            .iter()
            .all(|delivery| delivery.status == DeliveryStatus::Sent)
    );

    let sent = Delivery::query()
        .filter(Delivery::incident_update_id.eq(update.id))
        .filter(Delivery::status.eq(DeliveryStatus::Sent))
        .count()
        .await?;

    assert_eq!(sent, 3);

    Ok(())
}

#[laravel::test]
async fn starting_the_fan_out_twice_does_not_duplicate_deliveries(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    let subscriber = Subscriber::factory().create().await?;

    Subscription::factory()
        .for_team(team.id)
        .for_subscriber(subscriber.id)
        .create()
        .await?;

    let update =
        actions::incidents::publish_update(incident, IncidentStatus::Identified, "We are investigating.".to_owned())
            .await?;

    IncidentUpdateFanOut { update_id: update.id }
        .start()
        .unique(format!("incident-update.{}", update.id))
        .await?;

    let count = Delivery::query()
        .filter(Delivery::incident_update_id.eq(update.id))
        .count()
        .await?;

    assert_eq!(count, 1);

    Ok(())
}

#[laravel::test]
async fn an_invalid_status_transition_is_rejected(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).resolved().create().await?;

    let result = actions::incidents::publish_update(
        incident,
        IncidentStatus::Investigating,
        "Trying to reopen without a new incident.".to_owned(),
    )
    .await;

    assert!(result.is_err());

    Ok(())
}

#[laravel::test]
async fn a_resolved_incident_moves_to_public_history(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Cache stampede"))
        .create()
        .await?;

    app.get(format!("/{}", team.slug)).await.assert_see("Cache stampede");

    actions::incidents::publish_update(
        incident,
        IncidentStatus::Resolved,
        "The cache is warm and traffic is back to normal.".to_owned(),
    )
    .await?;

    app.get(format!("/{}", team.slug))
        .await
        .assert_ok()
        .assert_see("All systems operational.")
        .assert_see("Past incidents")
        .assert_see("Cache stampede");

    Ok(())
}

#[laravel::test]
async fn a_subscriber_only_receives_email_for_their_team(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let other_team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    let subscriber = Subscriber::factory().create().await?;

    Subscription::factory()
        .for_team(team.id)
        .for_subscriber(subscriber.id)
        .create()
        .await?;

    Subscription::factory()
        .for_team(other_team.id)
        .for_subscriber(subscriber.id)
        .create()
        .await?;

    let update =
        actions::incidents::publish_update(incident, IncidentStatus::Identified, "We found the cause.".to_owned())
            .await?;

    let deliveries = Delivery::query()
        .filter(Delivery::incident_update_id.eq(update.id))
        .get()
        .await?;

    assert_eq!(deliveries.len(), 1);
    assert_eq!(deliveries[0].channel, Channel::Email);

    Ok(())
}
