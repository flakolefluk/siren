use app::jobs::DeliverNotification;
use app::models::{
    Channel, Delivery, DeliveryStatus, Incident, IncidentStatus, IncidentUpdate, Subscriber, Subscription, Team,
};
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn delivering_the_same_notification_twice_sends_one_email(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    let update = create!(IncidentUpdate {
        incident_id: incident.id,
        status: IncidentStatus::Identified,
        body: "We found the cause.".to_owned(),
        published_at: laravel::now(),
    })
    .await?;

    let subscriber = Subscriber::factory().create().await?;

    let subscription = Subscription::factory()
        .for_team(team.id)
        .for_subscriber(subscriber.id)
        .create()
        .await?;

    let delivery = create!(Delivery {
        subscription_id: subscription.id,
        incident_update_id: update.id,
        channel: Channel::Email,
        status: DeliveryStatus::Pending,
        idempotency_key: format!("incident-update:{}:subscription:{}", update.id, subscription.id),
        error: None::<String>,
        sent_at: None::<Timestamp>,
    })
    .await?;

    let mail = mail::fake();

    app.job(DeliverNotification {
        delivery_id: delivery.id,
    })
    .await
    .assert_succeeded();

    app.job(DeliverNotification {
        delivery_id: delivery.id,
    })
    .await
    .assert_succeeded();

    mail.assert_sent_times::<Message>(1);

    let delivery = Delivery::find_or_fail(delivery.id).await?;
    assert_eq!(delivery.status, DeliveryStatus::Sent);
    assert!(delivery.sent_at.is_some());

    Ok(())
}
