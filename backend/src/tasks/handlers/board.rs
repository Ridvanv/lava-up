//! The board of a group (and, filtered by sprint, of a sprint).

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Reader, viewer};
use crate::{
    error::AppResult,
    http::{extract::ApiQuery, paths},
    tasks::{
        dto::{BoardQuery, BoardResponse},
        service::TaskService,
    },
};

/// A group's non-archived tasks as board columns, one per status in board
/// order, with each column's task count and points, its first cards, and
/// the board's progress, in one request. `sprint_id` gives the sprint board.
/// `404` if the caller cannot see the group.
#[utoipa::path(
    get, path = paths::tasks::BOARD, tag = "tasks",
    params(("id" = Uuid, Path, description = "Group id"), BoardQuery),
    responses(
        (status = 200, body = BoardResponse), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit, or backlog combined with sprint_id"),
    )
)]
pub async fn board(
    State(tasks): State<TaskService>,
    caller: Reader,
    Path(group_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<BoardQuery>,
) -> AppResult<Json<BoardResponse>> {
    let (filter, page) = query.into_parts()?;
    let board = tasks.board(viewer(&caller), group_id, filter, page).await?;
    Ok(Json(
        BoardResponse::from_board(&tasks, board, page, group_id).await?,
    ))
}
