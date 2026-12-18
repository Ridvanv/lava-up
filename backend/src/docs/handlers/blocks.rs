//! Markdown remains canonical; blocks are a projection of it.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use crate::{
    auth::{Authorized, require::ViewWork},
    docs::dto::{PageBlocksResponse, ReplacePageBlocksRequest},
    error::AppResult,
    http::{extract::ApiJson, paths},
    state::AppState,
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;

#[utoipa::path(
    get, path = paths::docs::PAGE_BLOCKS, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id")),
    responses((status = 200, body = PageBlocksResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(state): State<AppState>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PageBlocksResponse>> {
    let viewer = Viewer::of(&caller.session);
    let page = state.docs.get_page(viewer, id).await?;
    let blocks = state.docs.page_blocks(viewer, id).await?;
    Ok(Json(PageBlocksResponse {
        page_id: page.id,
        version: page.version,
        blocks,
    }))
}

#[utoipa::path(
    put, path = paths::docs::PAGE_BLOCKS, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id")),
    request_body = ReplacePageBlocksRequest,
    responses(
        (status = 200, body = PageBlocksResponse), (status = 401), (status = 404),
        (status = 409, description = "Stale version or archived page/doc"),
        (status = 422, description = "Invalid blocks or markdown validation failed"),
    )
)]
pub async fn replace(
    State(state): State<AppState>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<ReplacePageBlocksRequest>,
) -> AppResult<Json<PageBlocksResponse>> {
    let viewer = Viewer::of(&caller.session);
    let page = state
        .docs
        .replace_page_blocks(viewer, id, body.version, &body.blocks)
        .await?;
    let blocks = state.docs.page_blocks(viewer, id).await?;
    Ok(Json(PageBlocksResponse {
        page_id: page.id,
        version: page.version,
        blocks,
    }))
}
