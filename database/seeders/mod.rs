use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Channel, Membership, Role, Service, ServiceStatus, Subscriber, Subscription, Team, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let user = match User::query().filter(User::email.eq("test@example.com")).first().await? {
        Some(user) => user,
        None => {
            create!(User::factory() {
                name: "Test User",
                email: "test@example.com",
            })
            .await?
        }
    };

    let team = match Team::query().filter(Team::slug.eq("siren")).first().await? {
        Some(team) => team,
        None => {
            create!(Team {
                name: "Siren Demo",
                slug: "siren",
            })
            .await?
        }
    };

    if Service::query().filter(Service::team_id.eq(team.id)).count().await? == 0 {
        for (position, name) in ["API", "Dashboard", "Database"].into_iter().enumerate() {
            create!(Service {
                team_id: team.id,
                name: name.to_owned(),
                status: ServiceStatus::Operational,
                position: position as i64,
                group_name: None::<String>,
            })
            .await?;
        }
    }

    if Subscription::query()
        .filter(Subscription::team_id.eq(team.id))
        .count()
        .await?
        == 0
    {
        for email in ["oncall@example.com", "support@example.com", "customer@example.com"] {
            let subscriber = create!(Subscriber {
                email: Some(email.to_owned()),
                phone: None::<String>,
                verified_at: Some(laravel::now()),
            })
            .await?;

            create!(Subscription {
                subscriber_id: subscriber.id,
                team_id: team.id,
                service_id: None::<i64>,
                channel: Channel::Email,
                verified_at: Some(laravel::now()),
            })
            .await?;
        }
    }

    let membership_exists = Membership::query()
        .filter(Membership::team_id.eq(team.id))
        .filter(Membership::user_id.eq(user.id))
        .exists()
        .await?;

    if !membership_exists {
        create!(Membership {
            team_id: team.id,
            user_id: user.id,
            role: Role::Owner,
        })
        .await?;
    }

    Ok(())
}
