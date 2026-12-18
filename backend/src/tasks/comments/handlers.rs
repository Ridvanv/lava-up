//! HTTP handlers for comments. Everything needs `work.view` and access to
//! the task; deleting others' comments needs `comments.moderate`.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    dto::{CommentRequest, CommentResponse},
    model::Commenter,
    service::CommentService,
};
use crate::{
    auth::{Authorized, require::ViewWork},
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    live::NotificationService,
    pagination::{self, PageQuery, Paginated},
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;

/// The task's comments, oldest first, cursor-paginated.
#[utoipa::path(
    get, path = paths::comments::TASK_COMMENTS, tag = "comments",
    params(("id" = Uuid, Path, description = "Task id"), PageQuery),
    responses(
        (status = 200, body = Paginated<CommentResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn list(
    State(comments): State<CommentService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<PageQuery>,
) -> AppResult<Json<Paginated<CommentResponse>>> {
    let page = pagination::page(query.limit, query.cursor.as_deref())?;
    let rows = comments
        .list(Viewer::of(&caller.session), task_id, page)
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |comment| comment.id)))
}

/// Comment on a task. The commenter starts watching it.
#[utoipa::path(
    post, path = paths::comments::TASK_COMMENTS, tag = "comments",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = CommentRequest,
    responses(
        (status = 201, body = CommentResponse), (status = 404),
        (status = 409, description = "The task, group or workspace is archived"),
        (status = 422),
    )
)]
pub async fn create(
    State(comments): State<CommentService>,
    State(notifications): State<NotificationService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<CommentRequest>,
) -> AppResult<(StatusCode, Json<CommentResponse>)> {
    let body = body.into_body()?;
    let comment = comments
        .create(Viewer::of(&caller.session), task_id, &body)
        .await?;
    // Use the stored mentions: the service drops unknown ids and users who
    // cannot see the task, and notifications must follow the same rule.
    let mentioned = comment.mentions.iter().map(|label| label.user_id).collect();
    let actor = caller.session.user.id;
    notifications.comment_created(task_id, actor).await?;
    notifications
        .mention_created(task_id, mentioned, actor)
        .await?;
    Ok((StatusCode::CREATED, Json(comment.into())))
}

/// Edit your own comment; its mentions are taken from the new text.
#[utoipa::path(
    patch, path = paths::comments::ITEM, tag = "comments",
    params(("id" = Uuid, Path, description = "Comment id")),
    request_body = CommentRequest,
    responses(
        (status = 200, body = CommentResponse), (status = 403, description = "Not your comment"),
        (status = 404), (status = 409, description = "The task, group or workspace is archived"),
        (status = 422),
    )
)]
pub async fn update(
    State(comments): State<CommentService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<CommentRequest>,
) -> AppResult<Json<CommentResponse>> {
    let body = body.into_body()?;
    let comment = comments
        .update(Viewer::of(&caller.session), id, &body)
        .await?;
    Ok(Json(comment.into()))
}

/// Delete your own comment, or any comment with `comments.moderate`.
#[utoipa::path(
    delete, path = paths::comments::ITEM, tag = "comments",
    params(("id" = Uuid, Path, description = "Comment id")),
    responses(
        (status = 204), (status = 403, description = "Not your comment and no comments.moderate"),
        (status = 404), (status = 409, description = "The task, group or workspace is archived"),
    )
)]
pub async fn delete(
    State(comments): State<CommentService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    comments.delete(Commenter::of(&caller.session), id).await?;
    Ok(StatusCode::NO_CONTENT)
}
