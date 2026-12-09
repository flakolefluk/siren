use app::models::{Incident, Membership, Postmortem, PostmortemStatus, Role, Team, User};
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
async fn a_member_can_save_a_postmortem_draft(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Responder).await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.post(format!("/app/incidents/{}/postmortem", incident.id))
        .acting_as(&user)
        .form([
            ("body", "# Root cause\n\nThe connection pool was saturated."),
            ("submit_for_review", "false"),
        ])
        .await
        .assert_redirect();

    let postmortem = Postmortem::query()
        .filter(Postmortem::incident_id.eq(incident.id))
        .first()
        .await?
        .expect("the postmortem was stored");

    assert_eq!(postmortem.status, PostmortemStatus::Draft);
    assert_eq!(postmortem.author_id, Some(user.id));
    assert!(postmortem.html.contains("Root cause"));

    Ok(())
}

#[laravel::test]
async fn postmortem_markdown_escapes_raw_html(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.post(format!("/app/incidents/{}/postmortem", incident.id))
        .acting_as(&user)
        .form([
            ("body", "# Safe\n\n<script>alert('xss')</script>"),
            ("submit_for_review", "false"),
        ])
        .await
        .assert_redirect();

    let postmortem = Postmortem::query()
        .filter(Postmortem::incident_id.eq(incident.id))
        .first()
        .await?
        .expect("the postmortem was stored");

    assert!(!postmortem.html.contains("<script>"));
    assert!(postmortem.html.contains("&lt;script&gt;"));

    Ok(())
}

#[laravel::test]
async fn publishing_a_postmortem_shows_it_on_the_public_page(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.post(format!("/app/incidents/{}/postmortem", incident.id))
        .acting_as(&user)
        .form([
            ("body", "## What happened\n\nA cache stampede took the API down."),
            ("submit_for_review", "true"),
        ])
        .await
        .assert_redirect();

    app.post(format!("/app/incidents/{}/postmortem/publish", incident.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let postmortem = Postmortem::query()
        .filter(Postmortem::incident_id.eq(incident.id))
        .first()
        .await?
        .expect("the postmortem was stored");

    assert_eq!(postmortem.status, PostmortemStatus::Published);
    assert!(postmortem.published_at.is_some());

    app.get(format!("/{}/incidents/{}", team.slug, incident.id))
        .await
        .assert_ok()
        .assert_see("Postmortem")
        .assert_see("cache stampede");

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_write_postmortems(app: Application) -> laravel::Result<()> {
    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Viewer).await?;
    let incident = Incident::factory().for_team(team.id).create().await?;

    app.post(format!("/app/incidents/{}/postmortem", incident.id))
        .acting_as(&user)
        .form([("body", "Nope."), ("submit_for_review", "false")])
        .await
        .assert_forbidden();

    Ok(())
}
