//! The group's due-date board: generated day, week or month columns.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::Reader;
use crate::{
    error::AppResult,
    http::{extract::ApiQuery, paths},
    reporting::{
        dto::{DateBoardQuery, DateBoardResponse},
        service::ReportingService,
    },
    workspaces::model::Viewer,
};

/// Every requested bucket is returned, including buckets with no tasks.
#[utoipa::path(
    get, path = paths::reporting::DATE_BOARD, tag = "reporting",
    params(("id" = Uuid, Path, description = "Group id"), DateBoardQuery),
    responses(
        (status = 200, body = DateBoardResponse), (status = 401), (status = 404),
        (status = 422, description = "Invalid range, bucket, filter or cursor"),
    )
)]
pub async fn date_board(
    State(reporting): State<ReportingService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<DateBoardQuery>,
) -> AppResult<Json<DateBoardResponse>> {
    let parts = query.into_parts()?;
    let board = reporting
        .date_board(Viewer::of(&caller.session), id, parts)
        .await?;
    Ok(Json(DateBoardResponse::new(board, parts.page)))
}
