//! REST endpoints for saved rules and dry runs.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    automations::{
        AutomationService,
        dto::{
            AutomationResponse, CreateAutomationRequest, DryRunRequest, DryRunResponse,
            PatchAutomationRequest, SetEnabledRequest,
        },
    },
    http::{extract::ApiJson, paths},
};

use super::{Manager, Reader, manager, viewer};

#[utoipa::path(
    get,
    path = paths::automations::GROUP_AUTOMATIONS,
    tag = "automations",
    params(("id" = Uuid, Path, description = "Group id")),
    responses((status = 200, body = Vec<AutomationResponse>))
)]
pub async fn list(
    State(service): State<AutomationService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<AutomationResponse>>, crate::error::AppError> {
    Ok(Json(service.list_group(viewer(&caller), id).await?))
}

#[utoipa::path(
    post,
    path = paths::automations::GROUP_AUTOMATIONS,
    tag = "automations",
    request_body = CreateAutomationRequest,
    params(("id" = Uuid, Path, description = "Group id")),
    responses((status = 201, body = AutomationResponse))
)]
pub async fn create(
    State(service): State<AutomationService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateAutomationRequest>,
) -> Result<(StatusCode, Json<AutomationResponse>), crate::error::AppError> {
    let created = service
        .create(manager(&caller), Some(caller.session.user.id), id, body)
        .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[utoipa::path(
    get,
    path = paths::automations::AUTOMATION,
    tag = "automations",
    params(("id" = Uuid, Path, description = "Automation id")),
    responses((status = 200, body = AutomationResponse))
)]
pub async fn get(
    State(service): State<AutomationService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> Result<Json<AutomationResponse>, crate::error::AppError> {
    Ok(Json(service.get(viewer(&caller), id).await?))
}

#[utoipa::path(
    patch,
    path = paths::automations::AUTOMATION,
    tag = "automations",
    request_body = PatchAutomationRequest,
    params(("id" = Uuid, Path, description = "Automation id")),
    responses((status = 200, body = AutomationResponse))
)]
pub async fn update(
    State(service): State<AutomationService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<PatchAutomationRequest>,
) -> Result<Json<AutomationResponse>, crate::error::AppError> {
    Ok(Json(service.update(manager(&caller), id, body).await?))
}

#[utoipa::path(
    delete,
    path = paths::automations::AUTOMATION,
    tag = "automations",
    params(("id" = Uuid, Path, description = "Automation id")),
    responses((status = 204))
)]
pub async fn delete(
    State(service): State<AutomationService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::error::AppError> {
    service.delete(manager(&caller), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = paths::automations::ENABLED,
    tag = "automations",
    request_body = SetEnabledRequest,
    params(("id" = Uuid, Path, description = "Automation id")),
    responses((status = 200, body = AutomationResponse))
)]
pub async fn set_enabled(
    State(service): State<AutomationService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<SetEnabledRequest>,
) -> Result<Json<AutomationResponse>, crate::error::AppError> {
    Ok(Json(
        service
            .set_enabled(manager(&caller), id, body.enabled)
            .await?,
    ))
}

#[utoipa::path(
    post,
    path = paths::automations::TEST,
    tag = "automations",
    request_body = DryRunRequest,
    params(("id" = Uuid, Path, description = "Automation id")),
    responses((status = 200, body = DryRunResponse))
)]
pub async fn test(
    State(service): State<AutomationService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<DryRunRequest>,
) -> Result<Json<DryRunResponse>, crate::error::AppError> {
    Ok(Json(service.dry_run(viewer(&caller), id, body).await?))
}
