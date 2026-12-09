use app::actions;
use app::models::{Membership, PostmortemAttachment, Role, Team, User};
use laravel::http::client::Attachment;
use laravel::storage;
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
async fn members_can_upload_and_download_postmortem_attachments(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let incident = app::models::Incident::factory().for_team(team.id).create().await?;

    actions::postmortems::save(&incident, Some(user.id), "# Postmortem\n\nDetails.", true).await?;

    app.post(format!("/app/incidents/{}/postmortem/attachments", incident.id))
        .acting_as(&user)
        .attach("file", Attachment::fake("notes.txt", 128))
        .await
        .assert_redirect_to(format!("/app/incidents/{}", incident.id));

    let attachment = PostmortemAttachment::query()
        .first()
        .await?
        .expect("the attachment was stored");

    assert_eq!(attachment.name, "notes.txt");
    disk.assert_exists(&attachment.path).await;

    app.get(format!("/app/attachments/{}", attachment.id))
        .acting_as(&user)
        .await
        .assert_download("notes.txt");

    Ok(())
}

#[laravel::test]
async fn members_can_remove_postmortem_attachments(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    let team = Team::factory().create().await?;
    let user = member(team.id, Role::Owner).await?;
    let incident = app::models::Incident::factory().for_team(team.id).create().await?;

    actions::postmortems::save(&incident, Some(user.id), "# Postmortem", false).await?;

    app.post(format!("/app/incidents/{}/postmortem/attachments", incident.id))
        .acting_as(&user)
        .attach("file", Attachment::fake("notes.txt", 128))
        .await
        .assert_redirect();

    let attachment = PostmortemAttachment::query()
        .first()
        .await?
        .expect("the attachment was stored");
    let path = attachment.path.clone();

    app.delete(format!("/app/attachments/{}", attachment.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/app/incidents/{}", incident.id));

    assert!(PostmortemAttachment::find(attachment.id).await?.is_none());
    disk.assert_missing(&path).await;

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_upload_attachments(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;

    let team = Team::factory().create().await?;
    let owner = member(team.id, Role::Owner).await?;
    let viewer = member(team.id, Role::Viewer).await?;
    let incident = app::models::Incident::factory().for_team(team.id).create().await?;

    actions::postmortems::save(&incident, Some(owner.id), "# Postmortem", false).await?;

    app.post(format!("/app/incidents/{}/postmortem/attachments", incident.id))
        .acting_as(&viewer)
        .attach("file", Attachment::fake("notes.txt", 128))
        .await
        .assert_forbidden();

    Ok(())
}
