//! HTTP adapters for widgets, layouts and computed widget data.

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
        dto::{
            CreateWidgetRequest, DashboardDataResponse, LayoutRequest, PatchWidgetRequest,
            WidgetDataResponse, WidgetResponse,
        },
    },
    error::AppResult,
    http::{extract::ApiJson, paths},
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;

#[utoipa::path(
    post,
    path = paths::dashboards::WIDGETS,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Dashboard id")),
    request_body = CreateWidgetRequest,
    responses((status = 200, body = WidgetResponse))
)]
pub async fn create(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(request): ApiJson<CreateWidgetRequest>,
) -> AppResult<Json<WidgetResponse>> {
    Ok(Json(
        service
            .create_widget(Viewer::of(&caller.session), id, request.into_command()?)
            .await?,
    ))
}

#[utoipa::path(
    patch,
    path = paths::dashboards::WIDGET,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Widget id")),
    request_body = PatchWidgetRequest,
    responses((status = 200, body = WidgetResponse))
)]
pub async fn update(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(request): ApiJson<PatchWidgetRequest>,
) -> AppResult<Json<WidgetResponse>> {
    Ok(Json(
        service
            .update_widget(Viewer::of(&caller.session), id, request.into_command()?)
            .await?,
    ))
}

#[utoipa::path(
    delete,
    path = paths::dashboards::WIDGET,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Widget id")),
    responses((status = 204, description = "Deleted"))
)]
pub async fn delete(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    service
        .delete_widget(Viewer::of(&caller.session), id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = paths::dashboards::LAYOUT,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Dashboard id")),
    request_body = LayoutRequest,
    responses((status = 200, body = Vec<WidgetResponse>))
)]
pub async fn layout(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(request): ApiJson<LayoutRequest>,
) -> AppResult<Json<Vec<WidgetResponse>>> {
    Ok(Json(
        service
            .set_layout(Viewer::of(&caller.session), id, request.widgets)
            .await?,
    ))
}

#[utoipa::path(
    get,
    path = paths::dashboards::DATA,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Dashboard id")),
    responses((status = 200, body = DashboardDataResponse))
)]
pub async fn dashboard_data(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<DashboardDataResponse>> {
    Ok(Json(
        service
            .dashboard_data(Viewer::of(&caller.session), id)
            .await?,
    ))
}

#[utoipa::path(
    get,
    path = paths::dashboards::WIDGET_DATA,
    tag = "dashboards",
    params(("id" = Uuid, Path, description = "Widget id")),
    responses((status = 200, body = WidgetDataResponse))
)]
pub async fn widget_data(
    State(service): State<DashboardService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<WidgetDataResponse>> {
    Ok(Json(
        service.widget_data(Viewer::of(&caller.session), id).await?,
    ))
}
