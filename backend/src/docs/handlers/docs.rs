//! Docs: list, create, read, rename, archive and restore.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    auth::{Authorized, require::ViewWork},
    docs::{
        dto::{CreateDocRequest, DocResponse, DocsQuery, RenameDocRequest},
        repository::docs::DocFilter,
        service::{DocEditor, DocService},
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    pagination::{self, Paginated},
    state::AppState,
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;

/// The docs of a workspace the caller can see, optionally of one group.
#[utoipa::path(
    get, path = paths::docs::WORKSPACE_DOCS, tag = "docs",
    params(("id" = Uuid, Path, description = "Workspace id"), DocsQuery),
    responses(
        (status = 200, body = Paginated<DocResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn list(
    State(docs): State<DocService>,
    caller: Reader,
    Path(workspace_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<DocsQuery>,
) -> AppResult<Json<Paginated<DocResponse>>> {
    let page = pagination::page(query.limit, query.cursor.as_deref())?;
    let rows = docs
        .list(
            Viewer::of(&caller.session),
            workspace_id,
            DocFilter {
                group_id: query.group_id,
                sprint_id: query.sprint_id,
                folder_id: query.folder_id,
            },
            page,
        )
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |doc| doc.id)))
}

/// Creates a doc in a group (`group_id`), optionally in one of its sprints (`sprint_id`), or, without a
/// group, in the workspace, optionally in one of its folders (`folder_id`).
/// The caller must see the group or workspace.
#[utoipa::path(
    post, path = paths::docs::WORKSPACE_DOCS, tag = "docs",
    params(("id" = Uuid, Path, description = "Workspace id")),
    request_body = CreateDocRequest,
    responses(
        (status = 201, body = DocResponse), (status = 401), (status = 404),
        (status = 409, description = "The group or workspace is archived"),
        (status = 422),
    )
)]
pub async fn create(
    State(docs): State<DocService>,
    caller: Reader,
    Path(workspace_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateDocRequest>,
) -> AppResult<(StatusCode, Json<DocResponse>)> {
    let name = body.doc_name()?;
    let doc = docs
        .create(
            Viewer::of(&caller.session),
            workspace_id,
            &name,
            body.group_id,
            body.sprint_id,
            body.folder_id,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(doc.into())))
}

/// A doc the caller can see. Archived docs are readable.
#[utoipa::path(
    get, path = paths::docs::ITEM, tag = "docs",
    params(("id" = Uuid, Path, description = "Doc id")),
    responses((status = 200, body = DocResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(docs): State<DocService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<DocResponse>> {
    let doc = docs.get(Viewer::of(&caller.session), id).await?;
    Ok(Json(doc.into()))
}

/// Renames a doc. Archived docs are read-only (`409`).
#[utoipa::path(
    patch, path = paths::docs::ITEM, tag = "docs",
    params(("id" = Uuid, Path, description = "Doc id")),
    request_body = RenameDocRequest,
    responses(
        (status = 200, body = DocResponse), (status = 401), (status = 404),
        (status = 409, description = "The doc, group or workspace is archived"),
        (status = 422),
    )
)]
pub async fn rename(
    State(docs): State<DocService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<RenameDocRequest>,
) -> AppResult<Json<DocResponse>> {
    let name = body.doc_name()?;
    let doc = docs.rename(Viewer::of(&caller.session), id, &name).await?;
    Ok(Json(doc.into()))
}

/// Archives a doc. The creator and holders of `groups.manage` may do so (`403` otherwise).
#[utoipa::path(
    post, path = paths::docs::ARCHIVE, tag = "docs",
    params(("id" = Uuid, Path, description = "Doc id")),
    responses((status = 200, body = DocResponse), (status = 401), (status = 403), (status = 404))
)]
pub async fn archive(
    State(state): State<AppState>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<DocResponse>> {
    let doc = state
        .docs
        .set_archived(DocEditor::of(&caller.session), id, true)
        .await?;
    state.docs_realtime.end_doc(id).await?;
    Ok(Json(doc.into()))
}

/// Restores an archived doc. The creator and holders of `groups.manage` may do so.
#[utoipa::path(
    post, path = paths::docs::RESTORE, tag = "docs",
    params(("id" = Uuid, Path, description = "Doc id")),
    responses((status = 200, body = DocResponse), (status = 401), (status = 403), (status = 404))
)]
pub async fn restore(
    State(docs): State<DocService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<DocResponse>> {
    let doc = docs
        .set_archived(DocEditor::of(&caller.session), id, false)
        .await?;
    Ok(Json(doc.into()))
}
