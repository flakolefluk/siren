use app::models::{Delivery, Incident, IncidentUpdate, Membership, Role, Team, User};
use laravel::testing::prelude::*;

async fn member(team_id: i64, role: Role) -> laravel::Result<User> {
    let user = User::factory().create().await?;

    Membership::factory()
        .for_team(team_id)
        .for_user(user.id)
        .state(move |membership, _| membership.role(role))
        .create()
        .await?;

    Ok(user)
}

#[laravel::test]
async fn owners_see_the_incident_console(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;

    Incident::factory()
        .for_team(team.id)
        .state(|incident, _| incident.title("Console incident"))
        .create()
        .await?;

    app.get("/app/incidents")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Incidents/Index")
        .has_count("incidents", 1)
        .first("incidents", |incident| {
            incident.equals("title", "Console incident").etc()
        })
        .equals("can_update", true);

    Ok(())
}

#[laravel::test]
async fn a_member_can_declare_an_incident(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Responder).await?;

    app.post("/app/incidents")
        .acting_as(&user)
        .form([
            ("title", "Declared from the console"),
            ("impact", "major"),
            ("summary", "Responders are looking into it."),
        ])
        .await
        .assert_redirect();

    let incident = Incident::query()
        .filter(Incident::title.eq("Declared from the console"))
        .first()
        .await?
        .expect("the incident was created");

    assert_eq!(incident.team_id, team.id);
    assert_eq!(incident.summary, "Responders are looking into it.");

    Ok(())
}

#[laravel::test]
async fn the_console_can_publish_an_internal_note_without_notifying(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Admin).await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.post(format!("/app/incidents/{}/updates", incident.id))
        .acting_as(&user)
        .form([
            ("status", "identified"),
            ("body", "Internal note from the console."),
            ("is_internal", "true"),
            ("notify_subscribers", "false"),
        ])
        .await
        .assert_redirect();

    let update = IncidentUpdate::query()
        .filter(IncidentUpdate::incident_id.eq(incident.id))
        .first()
        .await?
        .expect("the update was stored");

    assert!(update.is_internal);
    assert!(!update.notify_subscribers);

    let deliveries = Delivery::query()
        .filter(Delivery::incident_update_id.eq(update.id))
        .count()
        .await?;
    assert_eq!(deliveries, 0);

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_declare_incidents(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Viewer).await?;

    app.post("/app/incidents")
        .acting_as(&user)
        .form([("title", "Nope"), ("impact", "minor")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_console_shows_similar_incidents(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;

    let incident = Incident::factory()
        .for_team(team.id)
        .state(|incident, _| {
            incident
                .title("Database connection pool exhausted")
                .summary("The primary database connection pool is saturated")
        })
        .create()
        .await?;

    let other = Incident::factory()
        .for_team(team.id)
        .state(|incident, _| {
            incident
                .title("Database latency after failover")
                .summary("The database connection pool is saturated again")
        })
        .resolved()
        .create()
        .await?;

    app.get(format!("/app/incidents/{}", incident.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Incidents/Show")
        .first("similar", |similar| similar.equals("id", other.id).etc());

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/app/incidents").await.assert_redirect_to("/login");
}
