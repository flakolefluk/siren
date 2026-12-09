use laravel::mail::{self, Message};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::url;

use crate::models::{Channel, Subscriber, Subscription, Team};
use crate::workflows::SubscriberVerification;

#[laravel::input]
#[validate(anyone)]
pub struct Subscribe {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

pub async fn store(team: Team, Valid(input): Valid<Subscribe>) -> laravel::Result<Redirect> {
    let subscriber = match Subscriber::query()
        .filter(Subscriber::email.eq(input.email.as_str()))
        .first()
        .await?
    {
        Some(subscriber) => subscriber,
        None => {
            create!(Subscriber {
                email: input.email,
                verified_at: None::<laravel::time::Timestamp>,
            })
            .await?
        }
    };

    let existing = Subscription::query()
        .filter(Subscription::subscriber_id.eq(subscriber.id))
        .filter(Subscription::team_id.eq(team.id))
        .filter(Subscription::channel.eq(Channel::Email))
        .first()
        .await?;

    if existing
        .as_ref()
        .is_some_and(|subscription| subscription.verified_at.is_some())
    {
        return Ok(Redirect::to(format!("/{}", team.slug)).with("status", "You are already subscribed."));
    }

    let subscription = match existing {
        Some(subscription) => subscription,
        None => {
            create!(Subscription {
                subscriber_id: subscriber.id,
                team_id: team.id,
                channel: Channel::Email,
                verified_at: None::<laravel::time::Timestamp>,
            })
            .await?
        }
    };

    let verify_url = url::temporary_signed_route(verify, 48.hours(), subscription.id)?;

    mail::to(subscriber.email.as_str())
        .send(
            Message::new()
                .subject(format!("Confirm your {} subscription", team.name))
                .view(view(
                    "mail.subscription_verification",
                    data! { team_name => team.name.clone(), verify_url },
                )),
        )
        .await?;

    SubscriberVerification {
        subscription_id: subscription.id,
    }
    .start()
    .unique(format!("subscriber.{}.verify", subscription.id))
    .await?;

    Ok(Redirect::to(format!("/{}", team.slug)).with("status", "Check your inbox to confirm your subscription."))
}

pub async fn verify(mut subscription: Subscription) -> laravel::Result<Redirect> {
    let team = Team::find_or_fail(subscription.team_id).await?;

    if subscription.verified_at.is_none() {
        let verified_at = laravel::now();

        update!(subscription {
            verified_at: Some(verified_at.clone())
        })
        .await?;

        let mut subscriber = Subscriber::find_or_fail(subscription.subscriber_id).await?;

        if subscriber.verified_at.is_none() {
            update!(subscriber {
                verified_at: Some(verified_at)
            })
            .await?;
        }
    }

    Ok(Redirect::to(format!("/{}", team.slug)).with("status", "Subscription confirmed."))
}

pub async fn unsubscribe(subscription: Subscription) -> laravel::Result<Redirect> {
    let team = Team::find_or_fail(subscription.team_id).await?;
    let subscriber_id = subscription.subscriber_id;

    Subscription::query()
        .filter(Subscription::id.eq(subscription.id))
        .delete()
        .await?;

    let remaining = Subscription::query()
        .filter(Subscription::subscriber_id.eq(subscriber_id))
        .count()
        .await?;

    if remaining == 0 {
        Subscriber::query()
            .filter(Subscriber::id.eq(subscriber_id))
            .delete()
            .await?;
    }

    Ok(Redirect::to(format!("/{}", team.slug)).with("status", "You have been unsubscribed."))
}
