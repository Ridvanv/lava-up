//! Pages: the tree, creating, reading, editing, moving, archiving and restoring.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    auth::{Authorized, require::ViewWork},
    docs::{
        dto::{
            CreatePageRequest, MovePageRequest, PageResponse, PageRowResponse, PagesQuery,
            UpdatePageRequest,
        },
        service::{DocService, POSITION_SORT},
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    pagination::{
        Paginated,
        sorted::{SortedCursor, SortedPageRequest},
    },
    state::AppState,
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;

/// The top-level pages of a doc, or the children of a page (`parent_page_id`),
/// by position. `archived=true` lists the archived ones instead.
#[utoipa::path(
    get, path = paths::docs::PAGES, tag = "docs",
    params(("id" = Uuid, Path, description = "Doc id"), PagesQuery),
    responses(
        (status = 200, body = Paginated<PageRowResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn children(
    State(docs): State<DocService>,
    caller: Reader,
    Path(doc_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<PagesQuery>,
) -> AppResult<Json<Paginated<PageRowResponse>>> {
    let page = SortedPageRequest::from_query(query.limit, query.cursor.as_deref(), POSITION_SORT)?;
    let rows = docs
        .children(
            Viewer::of(&caller.session),
            doc_id,
            query.parent_page_id,
            query.archived.unwrap_or(false),
            page,
        )
        .await?;
    Ok(Json(Paginated::from_sorted_rows(rows, page, |row| {
        SortedCursor {
            value: i64::from(row.position),
            id: row.id,
        }
    })))
}

/// Adds a page to a doc, under `parent_page_id` when given. The body is checked
/// (`422`): raw HTML, link schemes, files of other pages and unknown tasks are refused.
#[utoipa::path(
    post, path = paths::docs::PAGES, tag = "docs",
    params(("id" = Uuid, Path, description = "Doc id")),
    request_body = CreatePageRequest,
    responses(
        (status = 201, body = PageResponse), (status = 401), (status = 404),
        (status = 409, description = "The doc, group or workspace is archived, or the parent is archived"),
        (status = 422),
    )
)]
pub async fn create(
    State(docs): State<DocService>,
    caller: Reader,
    Path(doc_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreatePageRequest>,
) -> AppResult<(StatusCode, Json<PageResponse>)> {
    let (title, page_body) = body.content()?;
    let page = docs
        .create_page(
            Viewer::of(&caller.session),
            doc_id,
            &title,
            &page_body,
            body.parent_page_id,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(page.into())))
}

/// A page the caller can see, body included. Archived pages are readable.
#[utoipa::path(
    get, path = paths::docs::PAGE, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id")),
    responses((status = 200, body = PageResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(docs): State<DocService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PageResponse>> {
    let page = docs.get_page(Viewer::of(&caller.session), id).await?;
    Ok(Json(page.into()))
}

/// Edits a page's title or body. `version` is the version the edit started from:
/// a different current version is `409` with `fields.current_version`.
#[utoipa::path(
    patch, path = paths::docs::PAGE, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id")),
    request_body = UpdatePageRequest,
    responses(
        (status = 200, body = PageResponse), (status = 401), (status = 404),
        (status = 409, description = "The version is stale (stale_version), or the page, doc or group is archived"),
        (status = 422),
    )
)]
pub async fn edit(
    State(docs): State<DocService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdatePageRequest>,
) -> AppResult<Json<PageResponse>> {
    let edit = body.into_edit()?;
    let page = docs
        .edit_page(Viewer::of(&caller.session), id, edit)
        .await?;
    Ok(Json(page.into()))
}

/// Moves a page under another parent (`parent_page_id`, `null` for the top
/// level), placed after a sibling (`after_page_id`, `null` for the first).
#[utoipa::path(
    post, path = paths::docs::PAGE_MOVE, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id")),
    request_body = MovePageRequest,
    responses(
        (status = 200, body = PageResponse), (status = 401), (status = 404),
        (status = 409, description = "The page, doc or group is archived"),
        (status = 422, description = "Move into its own subtree, bad sibling, or too deep"),
    )
)]
pub async fn move_page(
    State(docs): State<DocService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<MovePageRequest>,
) -> AppResult<Json<PageResponse>> {
    let page = docs
        .move_page(Viewer::of(&caller.session), id, body.into_move())
        .await?;
    Ok(Json(page.into()))
}

/// Archives a page (read-only until restored).
#[utoipa::path(
    post, path = paths::docs::PAGE_ARCHIVE, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id")),
    responses((status = 200, body = PageResponse), (status = 401), (status = 404), (status = 409))
)]
pub async fn archive(
    State(state): State<AppState>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PageResponse>> {
    let page = state
        .docs
        .set_page_archived(Viewer::of(&caller.session), id, true)
        .await?;
    state.docs_realtime.end_page(id).await?;
    Ok(Json(page.into()))
}

/// Restores an archived page.
#[utoipa::path(
    post, path = paths::docs::PAGE_RESTORE, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id")),
    responses((status = 200, body = PageResponse), (status = 401), (status = 404), (status = 409))
)]
pub async fn restore(
    State(docs): State<DocService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PageResponse>> {
    let page = docs
        .set_page_archived(Viewer::of(&caller.session), id, false)
        .await?;
    Ok(Json(page.into()))
}
