//! HTTP handler for search.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{
    dto::{SearchHitResponse, SearchQuery},
    service::SearchService,
};
use crate::{
    auth::{Authorized, require::ViewWork},
    error::AppResult,
    http::{extract::ApiQuery, paths},
    pagination::{
        Paginated,
        sorted::{SortedCursor, SortedPageRequest},
    },
    workspaces::model::Viewer,
};

/// The sort tag of search cursors: by rank.
const RANK_SORT: u8 = 1;

/// Tasks and doc pages of the workspace that match the words, best matches
/// first. Only what the caller can see is returned.
#[utoipa::path(
    get, path = paths::search::WORKSPACE_SEARCH, tag = "search",
    params(("id" = Uuid, Path, description = "Workspace id"), SearchQuery),
    responses(
        (status = 200, body = Paginated<SearchHitResponse>), (status = 401), (status = 404),
        (status = 422, description = "Empty or too long query, invalid limit or cursor"),
    )
)]
pub async fn search(
    State(search): State<SearchService>,
    caller: Authorized<ViewWork>,
    Path(workspace_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<SearchQuery>,
) -> AppResult<Json<Paginated<SearchHitResponse>>> {
    let text = query.text()?;
    let page = SortedPageRequest::from_query(query.limit, query.cursor.as_deref(), RANK_SORT)?;
    let rows = search
        .search(Viewer::of(&caller.session), workspace_id, &text, page)
        .await?;
    Ok(Json(Paginated::from_sorted_rows(rows, page, |row| {
        SortedCursor {
            value: row.sort_value,
            id: row.id,
        }
    })))
}
