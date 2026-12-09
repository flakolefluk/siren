use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::actions::audit;
use crate::models::{Incident, IncidentPolicy, Postmortem, PostmortemAttachment, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadPostmortemAttachment {
    #[validate(required, max_kilobytes(2048))]
    pub file: UploadedFile,
}

pub async fn store(
    user: Authenticated<User>,
    incident: Incident,
    Valid(input): Valid<UploadPostmortemAttachment>,
) -> laravel::Result<Redirect> {
    user.authorize(IncidentPolicy::update, &incident).await?;

    let Some(postmortem) = Postmortem::query()
        .filter(Postmortem::incident_id.eq(incident.id))
        .first()
        .await?
    else {
        return Ok(Redirect::to(format!("/app/incidents/{}", incident.id))
            .with("status", "Save the postmortem before attaching files."));
    };

    let name = input.file.client_name().to_owned();
    let size = input.file.size() as i64;
    let content_type = input.file.content_type().map(str::to_owned);
    let path = input.file.store(format!("postmortems/{}", postmortem.id)).await?;

    let attachment = create!(PostmortemAttachment {
        postmortem_id: postmortem.id,
        uploaded_by: Some(user.id),
        name,
        path,
        content_type,
        size,
    })
    .await?;

    audit::record(
        incident.team_id,
        Some(user.id),
        "postmortem.attachment_added",
        "postmortem_attachment",
        attachment.id,
        Some(serde_json::json!({ "postmortem_id": postmortem.id })),
    )
    .await?;

    Ok(Redirect::to(format!("/app/incidents/{}", incident.id)))
}

pub async fn show(user: Authenticated<User>, attachment: PostmortemAttachment) -> laravel::Result<FileResponse> {
    let postmortem = Postmortem::find_or_fail(attachment.postmortem_id).await?;
    let incident = Incident::find_or_fail(postmortem.incident_id).await?;

    user.authorize(IncidentPolicy::view, &incident).await?;

    Ok(storage::download(&attachment.path)?.name(&attachment.name))
}

pub async fn destroy(user: Authenticated<User>, attachment: PostmortemAttachment) -> laravel::Result<Redirect> {
    let postmortem = Postmortem::find_or_fail(attachment.postmortem_id).await?;
    let incident = Incident::find_or_fail(postmortem.incident_id).await?;

    user.authorize(IncidentPolicy::update, &incident).await?;

    storage::delete(&attachment.path).await?;

    PostmortemAttachment::query()
        .filter(PostmortemAttachment::id.eq(attachment.id))
        .delete()
        .await?;

    audit::record(
        incident.team_id,
        Some(user.id),
        "postmortem.attachment_removed",
        "postmortem_attachment",
        attachment.id,
        Some(serde_json::json!({ "postmortem_id": postmortem.id })),
    )
    .await?;

    Ok(Redirect::to(format!("/app/incidents/{}", incident.id)))
}
