//! HTTP adapters for saved dashboards. Access checks are in the service;
//! these functions parse and map results.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    auth::{Authorized, require::ViewWork},
    dashboards::{
        DashboardService,
        dto::{CreateDashboardRequest, DashboardDetailResponse, PatchDashboardRequest},
    },
    http::{extract::ApiJson, paths},
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;

#[utoipa::path(
    get,
    path = paths::dashboards::WORKSPACE_DASHBOARDS,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Workspace id")),
    responses((status = 200, body = Vec<DashboardDetailResponse>))
)]
pub async fn list(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> axum::response::Result<Json<Vec<DashboardDetailResponse>>, crate::error::AppError> {
    Ok(Json(service.list(Viewer::of(&caller.session), id).await?))
}

#[utoipa::path(
    post,
    path = paths::dashboards::WORKSPACE_DASHBOARDS,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Workspace id")),
    request_body = CreateDashboardRequest,
    responses((status = 200, body = DashboardDetailResponse))
)]
pub async fn create(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(request): ApiJson<CreateDashboardRequest>,
) -> axum::response::Result<Json<DashboardDetailResponse>, crate::error::AppError> {
    Ok(Json(
        service
            .create(Viewer::of(&caller.session), id, request.into_command()?)
            .await?,
    ))
}

#[utoipa::path(
    get,
    path = paths::dashboards::DASHBOARD,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Dashboard id")),
    responses((status = 200, body = DashboardDetailResponse))
)]
pub async fn get(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> axum::response::Result<Json<DashboardDetailResponse>, crate::error::AppError> {
    Ok(Json(service.get(Viewer::of(&caller.session), id).await?))
}

#[utoipa::path(
    patch,
    path = paths::dashboards::DASHBOARD,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Dashboard id")),
    request_body = PatchDashboardRequest,
    responses((status = 200, body = DashboardDetailResponse))
)]
pub async fn update(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(request): ApiJson<PatchDashboardRequest>,
) -> axum::response::Result<Json<DashboardDetailResponse>, crate::error::AppError> {
    Ok(Json(
        service
            .update(Viewer::of(&caller.session), id, request.into_command()?)
            .await?,
    ))
}

#[utoipa::path(
    post,
    path = paths::dashboards::ARCHIVE,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Dashboard id")),
    responses((status = 204, description = "Archived"))
)]
pub async fn archive(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::error::AppError> {
    service.archive(Viewer::of(&caller.session), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = paths::dashboards::RESTORE,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Dashboard id")),
    responses((status = 204, description = "Restored"))
)]
pub async fn restore(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::error::AppError> {
    service.restore(Viewer::of(&caller.session), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = paths::dashboards::DASHBOARD,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Dashboard id")),
    responses((status = 204, description = "Deleted"))
)]
pub async fn delete(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::error::AppError> {
    service.delete(Viewer::of(&caller.session), id).await?;
    Ok(StatusCode::NO_CONTENT)
}
