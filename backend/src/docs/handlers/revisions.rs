//! A page's versions: the list, one version with its body, and restoring one.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use crate::{
    auth::{Authorized, require::ViewWork},
    docs::{
        dto::{PageResponse, RevisionDetailResponse, RevisionResponse},
        service::DocService,
    },
    error::AppResult,
    http::{extract::ApiQuery, paths},
    pagination::{self, PageQuery, Paginated},
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;

/// A page's versions, oldest first, cursor-paginated (without bodies).
#[utoipa::path(
    get, path = paths::docs::REVISIONS, tag = "docs",
    params(("id" = Uuid, Path, description = "Page id"), PageQuery),
    responses(
        (status = 200, body = Paginated<RevisionResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn list(
    State(docs): State<DocService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<PageQuery>,
) -> AppResult<Json<Paginated<RevisionResponse>>> {
    let page = pagination::page(query.limit, query.cursor.as_deref())?;
    let rows = docs
        .revisions(Viewer::of(&caller.session), id, page)
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |row| row.id)))
}

/// One version of a page, with its body.
#[utoipa::path(
    get, path = paths::docs::REVISION, tag = "docs",
    params(
        ("id" = Uuid, Path, description = "Page id"),
        ("version" = i32, Path, description = "Version number"),
    ),
    responses((status = 200, body = RevisionDetailResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(docs): State<DocService>,
    caller: Reader,
    Path((id, version)): Path<(Uuid, i32)>,
) -> AppResult<Json<RevisionDetailResponse>> {
    let revision = docs
        .revision(Viewer::of(&caller.session), id, version)
        .await?;
    Ok(Json(revision.into()))
}

/// Makes an old version the current one. It is saved as a new version.
#[utoipa::path(
    post, path = paths::docs::REVISION_RESTORE, tag = "docs",
    params(
        ("id" = Uuid, Path, description = "Page id"),
        ("version" = i32, Path, description = "Version number to restore"),
    ),
    responses(
        (status = 200, body = PageResponse), (status = 401), (status = 404),
        (status = 409, description = "The page, doc or group is archived"),
        (status = 422, description = "The old body refers to something that is gone now"),
    )
)]
pub async fn restore(
    State(docs): State<DocService>,
    caller: Reader,
    Path((id, version)): Path<(Uuid, i32)>,
) -> AppResult<Json<PageResponse>> {
    let page = docs
        .restore_revision(Viewer::of(&caller.session), id, version)
        .await?;
    Ok(Json(page.into()))
}
