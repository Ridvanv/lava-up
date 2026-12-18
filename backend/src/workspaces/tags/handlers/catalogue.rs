//! A workspace's tag list.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Admin, Reader};
use crate::{
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    pagination::Paginated,
    workspaces::{
        model::Viewer,
        tags::{
            dto::{CreateTagRequest, ListTagsQuery, TagResponse, UpdateTagRequest},
            service::TagService,
        },
    },
};

/// The workspace's tags, alphabetical (all of them; never paginated, at most
/// 200). `404` if the caller cannot see the workspace.
#[utoipa::path(
    get, path = paths::workspaces::TAGS, tag = "tags",
    params(("id" = Uuid, Path, description = "Workspace id"), ListTagsQuery),
    responses(
        (status = 200, body = Paginated<TagResponse>), (status = 401), (status = 404),
        (status = 422),
    )
)]
pub async fn list(
    State(tags): State<TagService>,
    caller: Reader,
    Path(workspace_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<ListTagsQuery>,
) -> AppResult<Json<Paginated<TagResponse>>> {
    let search = query.search()?;
    let rows = tags
        .list(Viewer::of(&caller.session), workspace_id, search.as_deref())
        .await?;
    Ok(Json(Paginated {
        items: rows.into_iter().map(Into::into).collect(),
        next_cursor: None,
    }))
}

/// Add a tag to the workspace's list, or get the existing one with this name
/// (`200` instead of `201`). Anyone who can see the workspace may do this.
#[utoipa::path(
    post, path = paths::workspaces::TAGS, tag = "tags",
    params(("id" = Uuid, Path, description = "Workspace id")),
    request_body = CreateTagRequest,
    responses(
        (status = 201, body = TagResponse, description = "Created"),
        (status = 200, body = TagResponse, description = "A tag with this name already existed"),
        (status = 401), (status = 404),
        (status = 409, description = "200 tags reached, or the workspace is archived"),
        (status = 422),
    )
)]
pub async fn create(
    State(tags): State<TagService>,
    caller: Reader,
    Path(workspace_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateTagRequest>,
) -> AppResult<(StatusCode, Json<TagResponse>)> {
    let (tag, created) = tags
        .create(
            Viewer::of(&caller.session),
            workspace_id,
            body.into_command()?,
        )
        .await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(tag.into())))
}

/// One tag. `404` if it does not exist or the caller cannot see its workspace.
#[utoipa::path(
    get, path = paths::tags::ITEM, tag = "tags",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TagResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(tags): State<TagService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TagResponse>> {
    Ok(Json(
        tags.get(Viewer::of(&caller.session), id).await?.into(),
    ))
}

/// Rename or recolor a tag everywhere it is used. Requires `workspaces.manage`.
#[utoipa::path(
    patch, path = paths::tags::ITEM, tag = "tags",
    params(("id" = Uuid, Path)),
    request_body = UpdateTagRequest,
    responses(
        (status = 200, body = TagResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, or the workspace is archived"),
        (status = 422),
    )
)]
pub async fn update(
    State(tags): State<TagService>,
    caller: Admin,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateTagRequest>,
) -> AppResult<Json<TagResponse>> {
    let tag = tags
        .update(Viewer::of(&caller.session), id, body.into_command()?)
        .await?;
    Ok(Json(tag.into()))
}

/// Delete a tag; it is removed from everything that carries it. Requires
/// `workspaces.manage`.
#[utoipa::path(
    delete, path = paths::tags::ITEM, tag = "tags",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "The workspace is archived"),
    )
)]
pub async fn delete(
    State(tags): State<TagService>,
    caller: Admin,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    tags.delete(Viewer::of(&caller.session), id).await?;
    Ok(StatusCode::NO_CONTENT)
}
