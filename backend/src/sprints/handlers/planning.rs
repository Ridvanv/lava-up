//! Planning tasks into sprints and back to the backlog.

use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::Planner;
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    sprints::{dto::PlanTasksRequest, service::SprintService},
    workspaces::model::Viewer,
};

/// Move top-level tasks of the sprint's group into a planned or active
/// sprint, from the backlog or another open sprint; their subtasks follow.
/// All tasks move or none. Requires `backlog.manage`.
#[utoipa::path(
    post, path = paths::sprints::TASKS, tag = "sprints",
    params(("id" = Uuid, Path, description = "Sprint id")),
    request_body = PlanTasksRequest,
    responses(
        (status = 204, description = "The tasks are in the sprint"), (status = 403), (status = 404),
        (status = 409, description = "The sprint is completed, a task is archived or in a completed sprint, or the group is archived"),
        (status = 422, description = "Not 1 to 100 distinct top-level tasks of the group"),
    )
)]
pub async fn add_tasks(
    State(sprints): State<SprintService>,
    caller: Planner,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<PlanTasksRequest>,
) -> AppResult<StatusCode> {
    let task_ids = body.into_task_ids()?;
    sprints
        .add_tasks(Viewer::of(&caller.session), id, &task_ids)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Return top-level tasks of a group from their open sprints to the backlog;
/// their subtasks follow. All tasks move or none. Requires `backlog.manage`.
#[utoipa::path(
    post, path = paths::sprints::BACKLOG, tag = "sprints",
    params(("id" = Uuid, Path, description = "Group id")),
    request_body = PlanTasksRequest,
    responses(
        (status = 204, description = "The tasks are in the backlog"), (status = 403), (status = 404),
        (status = 409, description = "A task is archived or in a completed sprint, or the group is archived"),
        (status = 422, description = "Not 1 to 100 distinct top-level tasks of the group"),
    )
)]
pub async fn return_to_backlog(
    State(sprints): State<SprintService>,
    caller: Planner,
    Path(group_id): Path<Uuid>,
    ApiJson(body): ApiJson<PlanTasksRequest>,
) -> AppResult<StatusCode> {
    let task_ids = body.into_task_ids()?;
    sprints
        .return_to_backlog(Viewer::of(&caller.session), group_id, &task_ids)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
