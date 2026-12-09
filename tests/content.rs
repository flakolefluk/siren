use app::actions;
use app::actions::incidents::PublishOptions;
use app::models::{AuditEvent, Delivery, Incident, IncidentStatus, Subscriber, Subscription, Team};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_public_page_shows_branding_and_past_incidents(app: Application) -> laravel::Result<()> {
    let team = Team::factory()
        .state(|team, _| {
            team.accent_color("#0f766e")
                .support_url(Some("https://support.example.com".to_owned()))
        })
        .create()
        .await?;

    Incident::factory()
        .for_team(team.id)
        .resolved()
        .state(|incident, _| incident.title("Resolved database failover"))
        .create()
        .await?;

    let response = app.get(format!("/{}", team.slug)).await;
    response
        .assert_ok()
        .assert_see("#0f766e")
        .assert_see("https://support.example.com")
        .assert_see("Resolved database failover");

    Ok(())
}

#[laravel::test]
async fn internal_notes_stay_out_of_the_public_timeline(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    actions::incidents::publish_update(
        incident.clone(),
        IncidentStatus::Identified,
        "Public update: we found the cause.".to_owned(),
    )
    .await?;

    actions::incidents::publish_update_with(
        incident.clone(),
        IncidentStatus::Monitoring,
        "Internal note: paging the database team.".to_owned(),
        PublishOptions {
            is_internal: true,
            ..PublishOptions::default()
        },
    )
    .await?;

    app.get(format!("/{}/incidents/{}", team.slug, incident.id))
        .await
        .assert_ok()
        .assert_see("Public update: we found the cause.")
        .assert_dont_see("Internal note: paging the database team.");

    Ok(())
}

#[laravel::test]
async fn the_status_feed_is_atom(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;

    Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Feed incident"))
        .create()
        .await?;

    app.get(format!("/{}/feed", team.slug))
        .await
        .assert_ok()
        .assert_header("content-type", "application/atom+xml; charset=utf-8")
        .assert_see("Feed incident");

    Ok(())
}

#[laravel::test]
async fn declaring_and_publishing_an_incident_records_audit_events(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = actions::incidents::declare(&team, "Audit me", app::models::Impact::Major).await?;

    actions::incidents::publish_update(incident.clone(), IncidentStatus::Identified, "We are on it.".to_owned())
        .await?;

    let declared = AuditEvent::query()
        .filter(AuditEvent::team_id.eq(team.id))
        .filter(AuditEvent::action.eq("incident.declared"))
        .count()
        .await?;
    assert_eq!(declared, 1);

    let published = AuditEvent::query()
        .filter(AuditEvent::team_id.eq(team.id))
        .filter(AuditEvent::action.eq("incident.update_published"))
        .count()
        .await?;
    assert_eq!(published, 1);

    Ok(())
}

#[laravel::test]
async fn updates_can_skip_subscriber_notifications(_app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    let subscriber = Subscriber::factory().create().await?;
    Subscription::factory()
        .for_team(team.id)
        .for_subscriber(subscriber.id)
        .create()
        .await?;

    let update = actions::incidents::publish_update_with(
        incident.clone(),
        IncidentStatus::Identified,
        "Quiet update.".to_owned(),
        PublishOptions {
            notify_subscribers: false,
            ..PublishOptions::default()
        },
    )
    .await?;

    let deliveries = Delivery::query()
        .filter(Delivery::incident_update_id.eq(update.id))
        .count()
        .await?;
    assert_eq!(deliveries, 0);

    let internal = actions::incidents::publish_update_with(
        incident,
        IncidentStatus::Monitoring,
        "Internal only.".to_owned(),
        PublishOptions {
            is_internal: true,
            ..PublishOptions::default()
        },
    )
    .await?;

    let deliveries = Delivery::query()
        .filter(Delivery::incident_update_id.eq(internal.id))
        .count()
        .await?;
    assert_eq!(deliveries, 0);

    Ok(())
}
