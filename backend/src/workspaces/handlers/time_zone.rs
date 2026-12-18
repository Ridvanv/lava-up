//! The workspace's time zone.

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
    workspaces::{dto::TimeZoneBody, service::WorkspaceService},
};

/// The IANA time zone the workspace counts its days in. `404` if the caller
/// cannot see the workspace.
#[utoipa::path(
    get, path = paths::workspaces::TIME_ZONE, tag = "workspaces",
    params(("id" = Uuid, Path, description = "Workspace id")),
    responses((status = 200, body = TimeZoneBody), (status = 401), (status = 404))
)]
pub async fn get(
    State(workspaces): State<WorkspaceService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TimeZoneBody>> {
    let time_zone = workspaces.time_zone(viewer(&caller), id).await?;
    Ok(Json(TimeZoneBody { time_zone }))
}

/// Change the time zone. Requires `workspaces.manage`. Stored time entries
/// keep their instants; only the days they fall on change.
#[utoipa::path(
    put, path = paths::workspaces::TIME_ZONE, tag = "workspaces",
    params(("id" = Uuid, Path, description = "Workspace id")),
    request_body = TimeZoneBody,
    responses(
        (status = 200, body = TimeZoneBody), (status = 403), (status = 404),
        (status = 409, description = "The workspace is archived"),
        (status = 422, description = "Not an IANA time zone name"),
    )
)]
pub async fn set(
    State(workspaces): State<WorkspaceService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<TimeZoneBody>,
) -> AppResult<Json<TimeZoneBody>> {
    let zone = body.into_zone()?;
    let time_zone = workspaces
        .set_time_zone(context(&caller, &client), id, &zone)
        .await?;
    Ok(Json(TimeZoneBody { time_zone }))
}
