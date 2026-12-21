use laravel::feature;
use laravel::mail::{self, Message};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::url;

use crate::features;
use crate::models::{Channel, Service, Subscriber, Subscription, Team};
use crate::workflows::SubscriberVerification;

#[laravel::input]
#[validate(anyone)]
pub struct Subscribe {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[serde(default)]
    pub service_id: Option<String>,
}

/// Subscribe to the default team's status page at `/subscribe`.
pub async fn store_home(Valid(input): Valid<Subscribe>) -> laravel::Result<Response> {
    match crate::http::handlers::status_pages::default_team().await? {
        Some(team) => Ok(store(team, Valid(input)).await?.into_response()),
        None => Ok((StatusCode::NOT_FOUND, "No status page configured").into_response()),
    }
}

pub async fn store(team: Team, Valid(input): Valid<Subscribe>) -> laravel::Result<Redirect> {
    laravel::context::add("team_id", team.id);
    let home = crate::http::handlers::status_pages::team_path(&team).await?;
    let service_id = input.service_id.as_deref().and_then(|value| value.parse::<i64>().ok());

    if let Some(service_id) = service_id {
        let service = Service::find_or_fail(service_id).await?;

        if service.team_id != team.id {
            return Ok(Redirect::to(home.clone()).with("status", "Unknown service."));
        }
    }

    let subscriber = match Subscriber::query()
        .filter(Subscriber::email.eq(input.email.as_str()))
        .first()
        .await?
    {
        Some(subscriber) => subscriber,
        None => {
            create!(Subscriber {
                email: Some(input.email),
                phone: None::<String>,
                verified_at: None::<laravel::time::Timestamp>,
            })
            .await?
        }
    };

    let existing = Subscription::query()
        .filter(Subscription::subscriber_id.eq(subscriber.id))
        .filter(Subscription::team_id.eq(team.id))
        .filter(Subscription::channel.eq(Channel::Email))
        .filter(match service_id {
            Some(service_id) => Subscription::service_id.eq(service_id),
            None => Subscription::service_id.is_null(),
        })
        .first()
        .await?;

    if existing
        .as_ref()
        .is_some_and(|subscription| subscription.verified_at.is_some())
    {
        return Ok(Redirect::to(home.clone()).with("status", "You are already subscribed."));
    }

    let subscription = match existing {
        Some(subscription) => subscription,
        None => {
            create!(Subscription {
                subscriber_id: subscriber.id,
                team_id: team.id,
                service_id,
                channel: Channel::Email,
                verified_at: None::<laravel::time::Timestamp>,
            })
            .await?
        }
    };

    let verify_url = url::temporary_signed_route(verify, 48.hours(), subscription.id)?;
    let Some(email) = subscriber.email.as_deref() else {
        return Ok(Redirect::to(home.clone()).with("status", "Missing email."));
    };

    mail::to(email)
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

    Ok(Redirect::to(home).with("status", "Check your inbox to confirm your subscription."))
}

#[laravel::input]
#[validate(anyone)]
pub struct SubscribeSms {
    #[validate(required, max_length(32))]
    pub phone: String,
    #[serde(default)]
    pub service_id: Option<String>,
}

/// Subscribe to SMS updates for the default team's status page at `/subscribe/sms`.
pub async fn store_sms_home(Valid(input): Valid<SubscribeSms>) -> laravel::Result<Response> {
    match crate::http::handlers::status_pages::default_team().await? {
        Some(team) => Ok(store_sms(team, Valid(input)).await?.into_response()),
        None => Ok((StatusCode::NOT_FOUND, "No status page configured").into_response()),
    }
}

pub async fn store_sms(team: Team, Valid(input): Valid<SubscribeSms>) -> laravel::Result<Redirect> {
    laravel::context::add("team_id", team.id);
    let home = crate::http::handlers::status_pages::team_path(&team).await?;

    if !feature::active(features::sms_notifications).await? {
        return Ok(Redirect::to(home.clone()).with("status", "SMS updates are not enabled."));
    }

    let service_id = input.service_id.as_deref().and_then(|value| value.parse::<i64>().ok());

    if let Some(service_id) = service_id {
        let service = Service::find_or_fail(service_id).await?;

        if service.team_id != team.id {
            return Ok(Redirect::to(home.clone()).with("status", "Unknown service."));
        }
    }

    let phone = input.phone.trim().to_owned();

    let subscriber = match Subscriber::query()
        .filter(Subscriber::phone.eq(phone.as_str()))
        .first()
        .await?
    {
        Some(subscriber) => subscriber,
        None => {
            create!(Subscriber {
                email: None::<String>,
                phone: Some(phone),
                verified_at: Some(laravel::now()),
            })
            .await?
        }
    };

    let existing = Subscription::query()
        .filter(Subscription::subscriber_id.eq(subscriber.id))
        .filter(Subscription::team_id.eq(team.id))
        .filter(Subscription::channel.eq(Channel::Sms))
        .filter(match service_id {
            Some(service_id) => Subscription::service_id.eq(service_id),
            None => Subscription::service_id.is_null(),
        })
        .first()
        .await?;

    if existing.is_none() {
        create!(Subscription {
            subscriber_id: subscriber.id,
            team_id: team.id,
            service_id,
            channel: Channel::Sms,
            verified_at: Some(laravel::now()),
        })
        .await?;
    }

    Ok(Redirect::to(home).with("status", "Subscribed to SMS updates."))
}

pub async fn verify(mut subscription: Subscription) -> laravel::Result<Redirect> {
    let team = Team::find_or_fail(subscription.team_id).await?;
    let home = crate::http::handlers::status_pages::team_path(&team).await?;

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

    Ok(Redirect::to(home).with("status", "Subscription confirmed."))
}

pub async fn unsubscribe(subscription: Subscription) -> laravel::Result<Redirect> {
    let team = Team::find_or_fail(subscription.team_id).await?;
    let home = crate::http::handlers::status_pages::team_path(&team).await?;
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

    Ok(Redirect::to(home).with("status", "You have been unsubscribed."))
}
