use app::actions;
use app::features;
use app::models::{Channel, Incident, IncidentStatus, Subscriber, Subscription, Team};
use app::services::sms::SmsSender;
use laravel::feature;
use laravel::testing::prelude::*;

#[laravel::test]
async fn sms_subscriptions_are_unavailable_until_the_flag_is_enabled(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;

    app.post(format!("/{}/subscribe/sms", team.slug))
        .form([("phone", "+15550100")])
        .await
        .assert_redirect();

    let count = Subscription::query()
        .filter(Subscription::team_id.eq(team.id))
        .count()
        .await?;
    assert_eq!(count, 0);

    Ok(())
}

#[laravel::test]
async fn sms_subscriptions_are_stored_when_enabled(app: Application) -> laravel::Result<()> {
    feature::activate(features::sms_notifications).await?;

    let team = Team::factory().create().await?;

    app.post(format!("/{}/subscribe/sms", team.slug))
        .form([("phone", "+15550100")])
        .await
        .assert_redirect();

    let subscription = Subscription::query()
        .filter(Subscription::team_id.eq(team.id))
        .first()
        .await?
        .expect("the SMS subscription was created");

    assert_eq!(subscription.channel, Channel::Sms);
    assert!(subscription.verified_at.is_some());

    let subscriber = Subscriber::find_or_fail(subscription.subscriber_id).await?;
    assert_eq!(subscriber.phone.as_deref(), Some("+15550100"));
    assert!(subscriber.email.is_none());

    Ok(())
}

#[laravel::test]
async fn sms_notifications_go_through_the_sms_gateway(app: Application) -> laravel::Result<()> {
    feature::activate(features::sms_notifications).await?;

    let team = Team::factory().create().await?;
    let subscriber = Subscriber::factory()
        .state(|subscriber, _| subscriber.email(None::<String>).phone(Some("+15550100".to_owned())))
        .create()
        .await?;

    Subscription::factory()
        .for_team(team.id)
        .for_subscriber(subscriber.id)
        .state(|subscription, _| subscription.channel(Channel::Sms))
        .create()
        .await?;

    let sms = app.swap(SmsSender::fake());

    let incident = Incident::factory().for_team(team.id).create().await?;
    actions::incidents::publish_update(incident, IncidentStatus::Identified, "We found the cause.".to_owned()).await?;

    let sent = sms.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "+15550100");
    assert!(sent[0].1.contains("We found the cause."));

    Ok(())
}
