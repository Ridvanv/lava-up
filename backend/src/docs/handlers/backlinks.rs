//! The pages that link to a task.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use crate::{
    auth::{Authorized, require::ViewWork},
    docs::{dto::BacklinkResponse, service::DocService},
    error::AppResult,
    http::{extract::ApiQuery, paths},
    pagination::{self, PageQuery, Paginated},
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;

/// The live pages that link to the task (`task:KEY` in their body) and that the
/// caller may see, cursor-paginated. `404` if the task is not visible.
#[utoipa::path(
    get, path = paths::docs::TASK_BACKLINKS, tag = "docs",
    params(("id" = Uuid, Path, description = "Task id"), PageQuery),
    responses(
        (status = 200, body = Paginated<BacklinkResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn of_task(
    State(docs): State<DocService>,
    caller: Reader,
    Path(task_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<PageQuery>,
) -> AppResult<Json<Paginated<BacklinkResponse>>> {
    let page = pagination::page(query.limit, query.cursor.as_deref())?;
    let rows = docs
        .backlinks(Viewer::of(&caller.session), task_id, page)
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |link| link.page_id)))
}
