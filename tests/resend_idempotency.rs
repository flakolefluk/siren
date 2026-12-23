use app::jobs::DeliverNotification;
use app::models::{
    Channel, Delivery, DeliveryStatus, Incident, IncidentStatus, IncidentUpdate, Subscriber, Subscription, Team,
};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

fn app_with_resend() -> Application {
    app::testing::configure()
        .with_envs([("MAIL_MAILER", "resend"), ("RESEND_API_KEY", "re_test_key")])
        .create()
}

#[laravel::test(app = app_with_resend)]
async fn resend_retries_reuse_the_delivery_idempotency_key(app: Application) -> laravel::Result<()> {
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
    let email = subscriber.email.clone().expect("subscriber has an email");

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

    let http = client::fake().with(
        "api.resend.com/*",
        client::sequence().push(500).push(json!({ "id": "email_123" })),
    );

    app.job(DeliverNotification {
        delivery_id: delivery.id,
    })
    .attempt(1)
    .await
    .assert_failed();

    let pending = Delivery::find_or_fail(delivery.id).await?;
    assert_eq!(pending.status, DeliveryStatus::Pending);

    app.job(DeliverNotification {
        delivery_id: delivery.id,
    })
    .attempt(2)
    .await
    .assert_succeeded();

    let expected_key = format!("delivery:{}", delivery.id);
    let sent = http.sent();
    assert_eq!(sent.len(), 2);

    for request in &sent {
        assert_eq!(request.url(), "https://api.resend.com/emails");
        assert!(request.has_header("idempotency-key", expected_key.as_str()));
        assert_eq!(request.data()["to"][0], email);
        assert!(
            request
                .data()
                .get("headers")
                .and_then(|headers| headers.get("Idempotency-Key"))
                .is_none()
        );
    }

    let delivery = Delivery::find_or_fail(delivery.id).await?;
    assert_eq!(delivery.status, DeliveryStatus::Sent);
    assert!(delivery.sent_at.is_some());

    Ok(())
}
