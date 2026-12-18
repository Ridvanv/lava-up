//! Planning a task: its epic. (Sprints are planned through the sprints API.)

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::viewer;
use crate::{
    auth::{Authorized, require::ManageBacklog},
    error::AppResult,
    http::{extract::ApiJson, paths},
    tasks::{
        dto::{SetEpicRequest, TaskResponse},
        service::TaskService,
    },
};

/// Put a top-level task into an active epic of its group, or take it out
/// with `null`; its subtasks follow. Requires `backlog.manage`.
#[utoipa::path(
    put, path = paths::tasks::EPIC, tag = "tasks",
    params(("id" = Uuid, Path)),
    request_body = SetEpicRequest,
    responses(
        (status = 200, body = TaskResponse), (status = 403), (status = 404),
        (status = 409, description = "The epic or the task is archived, or the group is archived"),
        (status = 422, description = "Not an epic of the task's group, or the task is a subtask"),
    )
)]
pub async fn set_epic(
    State(tasks): State<TaskService>,
    caller: Authorized<ManageBacklog>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<SetEpicRequest>,
) -> AppResult<Json<TaskResponse>> {
    let epic_id = body.into_epic_id()?;
    let task = tasks.set_epic(viewer(&caller), id, epic_id).await?;
    Ok(Json(task.into()))
}
