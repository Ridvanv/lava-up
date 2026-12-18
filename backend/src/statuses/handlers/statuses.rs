//! One status: viewing, editing, archiving, restoring and deleting it.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Manager, Reader};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    statuses::{
        dto::{StatusResponse, UpdateStatusRequest},
        service::StatusService,
    },
    workspaces::model::Viewer,
};

/// One status. `404` if it does not exist or the caller cannot see its group.
#[utoipa::path(
    get, path = paths::statuses::ITEM, tag = "statuses",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = StatusResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(statuses): State<StatusService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<StatusResponse>> {
    Ok(Json(
        statuses.get(Viewer::of(&caller.session), id).await?.into(),
    ))
}

/// Rename, recolor or recategorize a status, or make it the default.
/// Requires `statuses.manage`.
#[utoipa::path(
    patch, path = paths::statuses::ITEM, tag = "statuses",
    params(("id" = Uuid, Path)),
    request_body = UpdateStatusRequest,
    responses(
        (status = 200, body = StatusResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, or the status or its group is archived"),
        (status = 422),
    )
)]
pub async fn update(
    State(statuses): State<StatusService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateStatusRequest>,
) -> AppResult<Json<StatusResponse>> {
    let status = statuses
        .update(Viewer::of(&caller.session), id, body.into_command()?)
        .await?;
    Ok(Json(status.into()))
}

/// Archive a status (it can no longer be given to tasks). Requires
/// `statuses.manage`.
#[utoipa::path(
    post, path = paths::statuses::ARCHIVE, tag = "statuses",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = StatusResponse), (status = 403), (status = 404),
        (status = 409, description = "It is the default status, or the group is archived"),
    )
)]
pub async fn archive(
    State(statuses): State<StatusService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<StatusResponse>> {
    Ok(Json(
        statuses
            .archive(Viewer::of(&caller.session), id)
            .await?
            .into(),
    ))
}

/// Restore an archived status. Requires `statuses.manage`.
#[utoipa::path(
    post, path = paths::statuses::RESTORE, tag = "statuses",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = StatusResponse), (status = 403), (status = 404),
        (status = 409, description = "The group is archived"),
    )
)]
pub async fn restore(
    State(statuses): State<StatusService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<StatusResponse>> {
    Ok(Json(
        statuses
            .restore(Viewer::of(&caller.session), id)
            .await?
            .into(),
    ))
}

/// Delete a status permanently. Requires `statuses.manage`.
#[utoipa::path(
    delete, path = paths::statuses::ITEM, tag = "statuses",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "It is the default status, or the group is archived"),
    )
)]
pub async fn delete(
    State(statuses): State<StatusService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    statuses.delete(Viewer::of(&caller.session), id).await?;
    Ok(StatusCode::NO_CONTENT)
}
