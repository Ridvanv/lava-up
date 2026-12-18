//! Task lists: a group's tasks, a task's subtasks, "my tasks", and finding a
//! task by key.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Reader, page_of_tasks, viewer};
use crate::{
    error::AppResult,
    http::{extract::ApiQuery, paths},
    pagination::Paginated,
    tasks::{
        dto::{ListTasksQuery, MyTasksQuery, SubtaskDepth, SubtasksQuery, TaskResponse},
        service::TaskService,
    },
};

/// A group's tasks and subtasks, filtered and sorted (default: manual
/// order). Use `top_level=true` for the top-level tasks only.
#[utoipa::path(
    get, path = paths::tasks::GROUP_TASKS, tag = "tasks",
    params(("id" = Uuid, Path, description = "Group id"), ListTasksQuery),
    responses(
        (status = 200, body = Paginated<TaskResponse>), (status = 400), (status = 401),
        (status = 404), (status = 422),
    )
)]
pub async fn list(
    State(tasks): State<TaskService>,
    caller: Reader,
    Path(group_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<ListTasksQuery>,
) -> AppResult<Json<Paginated<TaskResponse>>> {
    let request = query.into_request()?;
    let rows = tasks
        .list(
            viewer(&caller),
            group_id,
            &request.filter,
            request.field_filter,
            request.order,
            request.page,
        )
        .await?;
    Ok(Json(
        page_of_tasks(&tasks, rows, request.page, request.order, Some(group_id)).await?,
    ))
}

/// A task's subtasks (default: direct ones, in manual order); `depth=all`
/// lists the whole subtree.
#[utoipa::path(
    get, path = paths::tasks::SUBTASKS, tag = "tasks",
    params(("id" = Uuid, Path), SubtasksQuery),
    responses(
        (status = 200, body = Paginated<TaskResponse>), (status = 400), (status = 401),
        (status = 404), (status = 422),
    )
)]
pub async fn subtasks(
    State(tasks): State<TaskService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<SubtasksQuery>,
) -> AppResult<Json<Paginated<TaskResponse>>> {
    let archived = query.archived.unwrap_or(false);
    let all_levels = query.depth.unwrap_or_default() == SubtaskDepth::All;
    let (order, page) = query.into_page()?;
    let rows = tasks
        .subtasks(viewer(&caller), id, all_levels, archived, order, page)
        .await?;
    Ok(Json(page_of_tasks(&tasks, rows, page, order, None).await?))
}

/// My tasks: the caller's assigned tasks and subtasks across every group
/// they belong to, filtered and sorted (default: due date, undated last).
#[utoipa::path(
    get, path = paths::tasks::MINE, tag = "tasks",
    params(MyTasksQuery),
    responses(
        (status = 200, body = Paginated<TaskResponse>), (status = 400), (status = 401),
        (status = 422),
    )
)]
pub async fn mine(
    State(tasks): State<TaskService>,
    caller: Reader,
    ApiQuery(query): ApiQuery<MyTasksQuery>,
) -> AppResult<Json<Paginated<TaskResponse>>> {
    let request = query.into_request()?;
    let rows = tasks
        .mine(
            viewer(&caller),
            &request.filter,
            request.order,
            request.page,
        )
        .await?;
    Ok(Json(
        page_of_tasks(&tasks, rows, request.page, request.order, None).await?,
    ))
}

/// A task by its key (e.g. `WEB-142`, any case) within a workspace. `404` if
/// there is no such task or the caller cannot see it.
#[utoipa::path(
    get, path = paths::tasks::BY_KEY, tag = "tasks",
    params(
        ("id" = Uuid, Path, description = "Workspace id"),
        ("key" = String, Path, description = "Task key", example = "WEB-142"),
    ),
    responses((status = 200, body = TaskResponse), (status = 401), (status = 404))
)]
pub async fn by_key(
    State(tasks): State<TaskService>,
    caller: Reader,
    Path((workspace_id, key)): Path<(Uuid, String)>,
) -> AppResult<Json<TaskResponse>> {
    let task = tasks
        .find_by_key(viewer(&caller), workspace_id, &key)
        .await?;
    Ok(Json(tasks.task_response(task).await?))
}
