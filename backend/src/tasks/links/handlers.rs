//! HTTP handlers for task links. Reading needs `work.view`; linking and
//! unlinking need `tasks.update_assigned` (the service then requires
//! `tasks.manage` or an assignment on the task).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    dto::{CreateLinkRequest, GroupLinksQuery, LinkResponse, TaskLinkResponse},
    service::LinkService,
};
use crate::{
    auth::{
        Authorized,
        require::{UpdateAssignedTasks, ViewWork},
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    pagination::Paginated,
    tasks::service::TaskEditor,
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;
type Editor = Authorized<UpdateAssignedTasks>;

/// The task's links whose other task the caller can see (at most 100).
#[utoipa::path(
    get, path = paths::links::TASK_LINKS, tag = "tasks",
    params(("id" = Uuid, Path, description = "Task id")),
    responses((status = 200, body = Paginated<TaskLinkResponse>), (status = 401), (status = 404))
)]
pub async fn of_task(
    State(links): State<LinkService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
) -> AppResult<Json<Paginated<TaskLinkResponse>>> {
    let rows = links.of_task(Viewer::of(&caller.session), task_id).await?;
    Ok(Json(Paginated {
        items: rows.into_iter().map(Into::into).collect(),
        next_cursor: None,
    }))
}

/// Link the task to another task of the workspace.
#[utoipa::path(
    post, path = paths::links::TASK_LINKS, tag = "tasks",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = CreateLinkRequest,
    responses(
        (status = 201, body = TaskLinkResponse), (status = 403), (status = 404),
        (status = 409, description = "Already linked this way, 100 links reached, or a task, group or workspace is archived"),
        (status = 422, description = "Not another task you can see in this workspace"),
    )
)]
pub async fn create(
    State(links): State<LinkService>,
    caller: Editor,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateLinkRequest>,
) -> AppResult<(StatusCode, Json<TaskLinkResponse>)> {
    let link = links
        .create(
            TaskEditor::of(&caller.session),
            task_id,
            body.task_id,
            body.relation,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(link.into())))
}

/// Remove a link (whoever may edit one of its tasks).
#[utoipa::path(
    delete, path = paths::links::ITEM, tag = "tasks",
    params(("id" = Uuid, Path, description = "Link id")),
    responses((status = 204), (status = 403), (status = 404), (status = 409, description = "A group or workspace is archived"))
)]
pub async fn delete(
    State(links): State<LinkService>,
    caller: Editor,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    links.delete(TaskEditor::of(&caller.session), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Links touching the group's tasks whose two tasks the caller can see, in
/// creation order: with `kind=blocks`, the dependencies for a timeline.
#[utoipa::path(
    get, path = paths::links::GROUP_LINKS, tag = "tasks",
    params(("id" = Uuid, Path, description = "Group id"), GroupLinksQuery),
    responses(
        (status = 200, body = Paginated<LinkResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn of_group(
    State(links): State<LinkService>,
    caller: Reader,
    Path(group_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<GroupLinksQuery>,
) -> AppResult<Json<Paginated<LinkResponse>>> {
    let (kind, page) = query.into_parts()?;
    let rows = links
        .of_group(Viewer::of(&caller.session), group_id, kind, page)
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |link| link.id)))
}
