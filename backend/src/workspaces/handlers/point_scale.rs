//! The workspace's story point scale.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Admin, Reader, context, viewer};
use crate::{
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
    workspaces::{dto::PointScaleBody, service::WorkspaceService},
};

/// The story point values tasks of this workspace may be estimated with,
/// ascending. `404` if the caller cannot see the workspace.
#[utoipa::path(
    get, path = paths::workspaces::POINT_SCALE, tag = "workspaces",
    params(("id" = Uuid, Path, description = "Workspace id")),
    responses((status = 200, body = PointScaleBody), (status = 401), (status = 404))
)]
pub async fn get(
    State(workspaces): State<WorkspaceService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PointScaleBody>> {
    let values = workspaces.point_scale(viewer(&caller), id).await?;
    Ok(Json(PointScaleBody { values }))
}

/// Replace the point scale. Existing estimates are kept. Requires
/// `workspaces.manage`.
#[utoipa::path(
    put, path = paths::workspaces::POINT_SCALE, tag = "workspaces",
    params(("id" = Uuid, Path, description = "Workspace id")),
    request_body = PointScaleBody,
    responses(
        (status = 200, body = PointScaleBody), (status = 403), (status = 404),
        (status = 409, description = "The workspace is archived"),
        (status = 422, description = "Not 1 to 20 distinct values from 0 to 100"),
    )
)]
pub async fn set(
    State(workspaces): State<WorkspaceService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<PointScaleBody>,
) -> AppResult<Json<PointScaleBody>> {
    let scale = body.into_scale()?;
    let values = workspaces
        .set_point_scale(context(&caller, &client), id, &scale)
        .await?;
    Ok(Json(PointScaleBody { values }))
}
