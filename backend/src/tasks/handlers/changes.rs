//! Ordering, assignees and tags of a task. Each returns the changed task.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Editor, Manager, editor, viewer};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    live::NotificationService,
    tasks::{
        dto::{MoveTaskRequest, TaskResponse},
        service::TaskService,
    },
};

/// Move a task among its siblings. Requires `tasks.manage`.
#[utoipa::path(
    put, path = paths::tasks::POSITION, tag = "tasks",
    params(("id" = Uuid, Path)),
    request_body = MoveTaskRequest,
    responses(
        (status = 200, body = TaskResponse), (status = 403), (status = 404),
        (status = 409, description = "Task, group or workspace archived"),
        (status = 422, description = "after_id is not a sibling"),
    )
)]
pub async fn move_task(
    State(tasks): State<TaskService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<MoveTaskRequest>,
) -> AppResult<Json<TaskResponse>> {
    let task = tasks.move_after(viewer(&caller), id, body.after_id).await?;
    Ok(Json(task.into()))
}

/// Assign a member of the task's group (no-op if already assigned).
/// Requires `tasks.manage`.
#[utoipa::path(
    put, path = paths::tasks::ASSIGNEE, tag = "tasks",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses(
        (status = 200, body = TaskResponse), (status = 403),
        (status = 404, description = "No such task or user"),
        (status = 409, description = "Not a group member, user deactivated, or task, group or workspace archived"),
    )
)]
pub async fn add_assignee(
    State(tasks): State<TaskService>,
    State(notifications): State<NotificationService>,
    caller: Manager,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TaskResponse>> {
    let was_assigned = tasks
        .get(viewer(&caller), id)
        .await?
        .assignees
        .iter()
        .any(|assignee| assignee.user_id == user_id);
    let task = tasks.add_assignee(viewer(&caller), id, user_id).await?;
    if !was_assigned {
        // Only a committed, real change creates a notification.
        notifications
            .task_assigned(id, user_id, caller.session.user.id)
            .await?;
    }
    Ok(Json(task.into()))
}

/// Unassign a user. Requires `tasks.manage`.
#[utoipa::path(
    delete, path = paths::tasks::ASSIGNEE, tag = "tasks",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses(
        (status = 200, body = TaskResponse), (status = 403),
        (status = 404, description = "No such task, or the user is not assigned"),
        (status = 409, description = "Task, group or workspace archived"),
    )
)]
pub async fn remove_assignee(
    State(tasks): State<TaskService>,
    caller: Manager,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TaskResponse>> {
    let task = tasks.remove_assignee(viewer(&caller), id, user_id).await?;
    Ok(Json(task.into()))
}

/// Put a tag of the task's workspace on the task (no-op if already there).
/// Allowed to whoever may edit the task. To tag with a new name, create it
/// first with `POST /workspaces/{id}/tags` (get-or-create).
#[utoipa::path(
    put, path = paths::tasks::TAG, tag = "tasks",
    params(("id" = Uuid, Path, description = "Task id"), ("tag_id" = Uuid, Path)),
    responses(
        (status = 200, body = TaskResponse), (status = 403),
        (status = 404, description = "No such task, or the tag is not in its workspace's list"),
        (status = 409, description = "20 tags reached, or task, group or workspace archived"),
    )
)]
pub async fn add_tag(
    State(tasks): State<TaskService>,
    caller: Editor,
    Path((id, tag_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TaskResponse>> {
    let task = tasks.add_tag(editor(&caller), id, tag_id).await?;
    Ok(Json(task.into()))
}

/// Take a tag off the task. Allowed to whoever may edit the task.
#[utoipa::path(
    delete, path = paths::tasks::TAG, tag = "tasks",
    params(("id" = Uuid, Path, description = "Task id"), ("tag_id" = Uuid, Path)),
    responses(
        (status = 200, body = TaskResponse), (status = 403),
        (status = 404, description = "No such task, or the tag is not on it"),
        (status = 409, description = "Task, group or workspace archived"),
    )
)]
pub async fn remove_tag(
    State(tasks): State<TaskService>,
    caller: Editor,
    Path((id, tag_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TaskResponse>> {
    let task = tasks.remove_tag(editor(&caller), id, tag_id).await?;
    Ok(Json(task.into()))
}
