use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Channel, Service, ServiceStatus, Subscriber, Subscription, Team, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if !User::query()
        .filter(User::email.eq("test@example.com"))
        .exists()
        .await?
    {
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        })
        .await?;
    }

    if Team::query().filter(Team::slug.eq("siren")).exists().await? {
        return Ok(());
    }

    let team = create!(Team {
        name: "Siren Demo",
        slug: "siren",
    })
    .await?;

    for (position, name) in ["API", "Dashboard", "Database"].into_iter().enumerate() {
        create!(Service {
            team_id: team.id,
            name: name.to_owned(),
            status: ServiceStatus::Operational,
            position: position as i64,
        })
        .await?;
    }

    for email in ["oncall@example.com", "support@example.com", "customer@example.com"] {
        let subscriber = create!(Subscriber {
            email: email.to_owned(),
            verified_at: Some(laravel::now()),
        })
        .await?;

        create!(Subscription {
            subscriber_id: subscriber.id,
            team_id: team.id,
            channel: Channel::Email,
            verified_at: Some(laravel::now()),
        })
        .await?;
    }

    Ok(())
}
