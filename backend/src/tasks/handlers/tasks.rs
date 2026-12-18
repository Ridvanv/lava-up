//! Creating, reading, editing, archiving and deleting single tasks.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Deleter, Editor, Manager, Reader, editor, viewer};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    live::NotificationService,
    tasks::{
        dto::{CreateTaskRequest, TaskResponse, UpdateTaskRequest},
        service::TaskService,
    },
};

/// Create a task, or a subtask with `parent_task_id`, in a group the caller
/// can see. It gets the group's next key number and, unless given, the
/// group's default status. Requires `tasks.manage`.
#[utoipa::path(
    post, path = paths::tasks::GROUP_TASKS, tag = "tasks",
    params(("id" = Uuid, Path, description = "Group id")),
    request_body = CreateTaskRequest,
    responses(
        (status = 201, body = TaskResponse), (status = 403), (status = 404),
        (status = 409, description = "The group, its workspace or the parent task is archived"),
        (status = 422, description = "Invalid field, unusable status or parent"),
    )
)]
pub async fn create(
    State(tasks): State<TaskService>,
    caller: Manager,
    Path(group_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateTaskRequest>,
) -> AppResult<(StatusCode, Json<TaskResponse>)> {
    let task = tasks
        .create(viewer(&caller), group_id, body.into_command()?)
        .await?;
    Ok((StatusCode::CREATED, Json(tasks.task_response(task).await?)))
}

/// One task. `404` if it does not exist or the caller cannot see its group.
#[utoipa::path(
    get, path = paths::tasks::ITEM, tag = "tasks",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TaskResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(tasks): State<TaskService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TaskResponse>> {
    let task = tasks.get(viewer(&caller), id).await?;
    Ok(Json(tasks.task_response(task).await?))
}

/// Edit a task: title, description, status, priority, dates, parent.
/// Holders of `tasks.manage` may edit any task; everyone else only tasks
/// assigned to them, and never the parent.
#[utoipa::path(
    patch, path = paths::tasks::ITEM, tag = "tasks",
    params(("id" = Uuid, Path)),
    request_body = UpdateTaskRequest,
    responses(
        (status = 200, body = TaskResponse),
        (status = 403, description = "Not assigned, or changing the parent without tasks.manage"),
        (status = 404),
        (status = 409, description = "Task, group or workspace archived, or a task with subtasks made a subtask"),
        (status = 422, description = "Invalid field, unusable status or parent, start after due"),
    )
)]
pub async fn update(
    State(tasks): State<TaskService>,
    State(notifications): State<NotificationService>,
    caller: Editor,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateTaskRequest>,
) -> AppResult<Json<TaskResponse>> {
    let new_status = body.status_id;
    let previous_status = tasks.get(viewer(&caller), id).await?.status_id;
    let task = tasks
        .update(editor(&caller), id, body.into_command()?)
        .await?;
    if new_status.is_some_and(|status| status != previous_status) {
        notifications
            .task_status_changed(id, caller.session.user.id)
            .await?;
    }
    Ok(Json(tasks.task_response(task).await?))
}

/// Archive a task and its subtasks. Requires `tasks.manage`.
#[utoipa::path(
    post, path = paths::tasks::ARCHIVE, tag = "tasks",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = TaskResponse), (status = 403), (status = 404),
        (status = 409, description = "The group or its workspace is archived"),
    )
)]
pub async fn archive(
    State(tasks): State<TaskService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TaskResponse>> {
    let task = tasks.archive(viewer(&caller), id).await?;
    Ok(Json(tasks.task_response(task).await?))
}

/// Restore a task and the subtasks archived with it. Requires `tasks.manage`.
#[utoipa::path(
    post, path = paths::tasks::RESTORE, tag = "tasks",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = TaskResponse), (status = 403), (status = 404),
        (status = 409, description = "The parent task, the group or its workspace is archived"),
    )
)]
pub async fn restore(
    State(tasks): State<TaskService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TaskResponse>> {
    let task = tasks.restore(viewer(&caller), id).await?;
    Ok(Json(tasks.task_response(task).await?))
}

/// Delete a task permanently, with its subtasks and history. Requires
/// `tasks.delete` (Admin, Project Manager).
#[utoipa::path(
    delete, path = paths::tasks::ITEM, tag = "tasks",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "The group or its workspace is archived"),
    )
)]
pub async fn delete(
    State(tasks): State<TaskService>,
    caller: Deleter,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    tasks.delete(viewer(&caller), id).await?;
    Ok(StatusCode::NO_CONTENT)
}
