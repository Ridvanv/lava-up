//! Starting and completing sprints.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::Manager;
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    live::NotificationService,
    sprints::{
        dto::{CompleteSprintRequest, SprintResponse},
        service::SprintService,
    },
    workspaces::model::Viewer,
};

/// Start a planned sprint (several sprints of a group may be active at
/// once). Starting an active sprint changes nothing. Requires `sprints.manage`.
#[utoipa::path(
    post, path = paths::sprints::START, tag = "sprints",
    params(("id" = Uuid, Path, description = "Sprint id")),
    responses(
        (status = 200, body = SprintResponse), (status = 403), (status = 404),
        (status = 409, description = "The sprint is completed, or the group is archived"),
    )
)]
pub async fn start(
    State(sprints): State<SprintService>,
    State(notifications): State<NotificationService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SprintResponse>> {
    let was_started = sprints
        .get(Viewer::of(&caller.session), id)
        .await?
        .started_at
        .is_some();
    let sprint = sprints.start(Viewer::of(&caller.session), id).await?;
    if !was_started {
        notifications
            .sprint_changed(sprint.id, sprint.group_id, caller.session.user.id, false)
            .await?;
    }
    Ok(Json(sprint.into()))
}

/// Complete an active sprint. Its unfinished top-level tasks (status
/// category `not_started` or `active`, not archived) move with their subtasks
/// to the backlog or to `move_to_sprint_id`; finished tasks stay. Requires
/// `sprints.manage`.
#[utoipa::path(
    post, path = paths::sprints::COMPLETE, tag = "sprints",
    params(("id" = Uuid, Path, description = "Sprint id")),
    request_body = CompleteSprintRequest,
    responses(
        (status = 200, body = SprintResponse), (status = 403), (status = 404),
        (status = 409, description = "The sprint is planned or already completed, or the group is archived"),
        (status = 422, description = "move_to_sprint_id is not another planned or active sprint of the group"),
    )
)]
pub async fn complete(
    State(sprints): State<SprintService>,
    State(notifications): State<NotificationService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<CompleteSprintRequest>,
) -> AppResult<Json<SprintResponse>> {
    let sprint = sprints
        .complete(Viewer::of(&caller.session), id, body.move_to_sprint_id)
        .await?;
    notifications
        .sprint_changed(sprint.id, sprint.group_id, caller.session.user.id, true)
        .await?;
    Ok(Json(sprint.into()))
}
