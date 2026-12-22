use app::http::handlers::subscriptions;
use app::models::{Subscriber, Subscription, Team};
use laravel::mail::{self, Message};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::url;

fn path_of(url: &str) -> String {
    let after_scheme = url.split("://").nth(1).unwrap_or(url);

    match after_scheme.find('/') {
        Some(index) => after_scheme[index..].to_owned(),
        None => "/".to_owned(),
    }
}

#[laravel::test]
async fn subscribing_sends_a_verification_link_and_requires_confirmation(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let mail = mail::fake();

    app.post(format!("/{}/subscribe", team.slug))
        .form([("email", "new-subscriber@example.com")])
        .await
        .assert_redirect_to("/");

    mail.assert_sent_where::<Message>(|sent| {
        sent.has_to("new-subscriber@example.com") && sent.subject().contains("Confirm")
    });

    let subscription = Subscription::query()
        .filter(Subscription::team_id.eq(team.id))
        .first()
        .await?
        .expect("the subscription was created");

    assert!(subscription.verified_at.is_none());

    let subscriber = Subscriber::find_or_fail(subscription.subscriber_id).await?;
    assert!(subscriber.verified_at.is_none());

    let verify_url = url::temporary_signed_route(subscriptions::verify, 48.hours(), subscription.id)?;

    app.get(path_of(&verify_url)).await.assert_redirect_to("/");

    let subscription = Subscription::find_or_fail(subscription.id).await?;
    assert!(subscription.verified_at.is_some());

    let subscriber = Subscriber::find_or_fail(subscription.subscriber_id).await?;
    assert!(subscriber.verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_missing_signature_cannot_confirm_a_subscription(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let subscriber = Subscriber::factory().unverified().create().await?;
    let subscription = Subscription::factory()
        .for_team(team.id)
        .for_subscriber(subscriber.id)
        .state(|subscription, _| subscription.verified_at(None::<laravel::time::Timestamp>))
        .create()
        .await?;

    app.get(format!("/subscribe/verify/{}", subscription.id))
        .await
        .assert_forbidden();

    let subscription = Subscription::find_or_fail(subscription.id).await?;
    assert!(subscription.verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn a_signed_unsubscribe_link_removes_the_subscription(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let subscriber = Subscriber::factory().create().await?;
    let subscription = Subscription::factory()
        .for_team(team.id)
        .for_subscriber(subscriber.id)
        .create()
        .await?;

    let unsubscribe_url = url::temporary_signed_route(subscriptions::unsubscribe, 30.days(), subscription.id)?;

    app.get(path_of(&unsubscribe_url)).await.assert_redirect_to("/");

    assert!(Subscription::find(subscription.id).await?.is_none());
    assert!(Subscriber::find(subscriber.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn subscribing_twice_keeps_one_subscription(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let _mail = mail::fake();

    for _ in 0..2 {
        app.post(format!("/{}/subscribe", team.slug))
            .form([("email", "repeat@example.com")])
            .await
            .assert_redirect();
    }

    let count = Subscription::query()
        .filter(Subscription::team_id.eq(team.id))
        .count()
        .await?;

    assert_eq!(count, 1);

    Ok(())
}

#[laravel::test]
async fn subscribing_from_the_root_uses_the_default_team(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let _mail = mail::fake();

    app.post("/subscribe")
        .form([("email", "root-subscriber@example.com")])
        .await
        .assert_redirect_to("/");

    let subscription = Subscription::query()
        .filter(Subscription::team_id.eq(team.id))
        .first()
        .await?
        .expect("the root subscription was created");

    let subscriber = Subscriber::find_or_fail(subscription.subscriber_id).await?;
    assert_eq!(subscriber.email.as_deref(), Some("root-subscriber@example.com"));

    Ok(())
}
