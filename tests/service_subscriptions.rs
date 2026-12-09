use app::actions;
use app::models::{Delivery, Incident, IncidentStatus, Service, ServiceStatus, Subscriber, Subscription, Team};
use laravel::testing::prelude::*;

async fn subscribe(team_id: i64, service_id: Option<i64>) -> laravel::Result<Subscription> {
    let subscriber = Subscriber::factory().create().await?;

    Subscription::factory()
        .for_team(team_id)
        .for_subscriber(subscriber.id)
        .state(move |subscription, _| subscription.service_id(service_id))
        .create()
        .await
}

#[laravel::test]
async fn subscribing_to_a_service_records_the_service(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let service = Service::factory().for_team(team.id).create().await?;
    let _mail = laravel::mail::fake();

    app.post(format!("/{}/subscribe", team.slug))
        .form([
            ("email", "service-subscriber@example.com"),
            ("service_id", service.id.to_string().as_str()),
        ])
        .await
        .assert_redirect();

    let subscription = Subscription::query()
        .filter(Subscription::team_id.eq(team.id))
        .first()
        .await?
        .expect("the subscription was created");

    assert_eq!(subscription.service_id, Some(service.id));

    Ok(())
}

#[laravel::test]
async fn fan_out_respects_service_subscriptions(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let service_a = Service::factory().for_team(team.id).create().await?;
    let service_b = Service::factory().for_team(team.id).create().await?;

    let team_wide = subscribe(team.id, None).await?;
    let for_a = subscribe(team.id, Some(service_a.id)).await?;
    let for_b = subscribe(team.id, Some(service_b.id)).await?;

    let incident = Incident::factory().for_team(team.id).create().await?;
    actions::incidents::set_service_impact(&incident, service_a.id, ServiceStatus::Degraded, None).await?;

    let update = actions::incidents::publish_update(
        incident,
        IncidentStatus::Identified,
        "Only service A subscribers should receive this.".to_owned(),
    )
    .await?;

    let deliveries = Delivery::query()
        .filter(Delivery::incident_update_id.eq(update.id))
        .get()
        .await?;

    let subscription_ids: Vec<i64> = deliveries.iter().map(|delivery| delivery.subscription_id).collect();

    assert_eq!(subscription_ids.len(), 2);
    assert!(subscription_ids.contains(&team_wide.id));
    assert!(subscription_ids.contains(&for_a.id));
    assert!(!subscription_ids.contains(&for_b.id));

    Ok(())
}

#[laravel::test]
async fn an_incident_without_affected_services_notifies_everyone(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let service = Service::factory().for_team(team.id).create().await?;

    subscribe(team.id, None).await?;
    subscribe(team.id, Some(service.id)).await?;

    let incident = Incident::factory().for_team(team.id).create().await?;
    let update =
        actions::incidents::publish_update(incident, IncidentStatus::Identified, "Broad update.".to_owned()).await?;

    let count = Delivery::query()
        .filter(Delivery::incident_update_id.eq(update.id))
        .count()
        .await?;

    assert_eq!(count, 2);

    Ok(())
}
