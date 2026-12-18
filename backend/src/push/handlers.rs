use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    auth::AuthSession,
    error::{AppError, AppResult},
    push::{
        PushDeviceResponse, PushPreferenceResponse, PushService, RegisterDeviceRequest,
        UpdatePushPreferenceRequest,
    },
};

/// List the caller's registered push devices.
#[utoipa::path(
    get, path = crate::http::paths::push::DEVICES, tag = "push",
    responses((status = 200, body = Vec<PushDeviceResponse>), (status = 401))
)]
pub async fn list_devices(
    State(push): State<PushService>,
    caller: AuthSession,
) -> AppResult<Json<Vec<PushDeviceResponse>>> {
    let rows = push.list_devices(caller.user.id).await?;
    Ok(Json(rows.into_iter().map(to_response).collect()))
}

/// Register or rotate a push device token for the caller.
#[utoipa::path(
    post, path = crate::http::paths::push::DEVICES, tag = "push",
    request_body = RegisterDeviceRequest,
    responses((status = 200, body = PushDeviceResponse), (status = 401), (status = 422))
)]
pub async fn register_device(
    State(push): State<PushService>,
    caller: AuthSession,
    Json(body): Json<RegisterDeviceRequest>,
) -> AppResult<(StatusCode, Json<PushDeviceResponse>)> {
    let device = push
        .register_device(
            caller.user.id,
            body.platform,
            body.token,
            body.app_id,
            body.device_name,
        )
        .await?;
    Ok((StatusCode::OK, Json(to_response(device))))
}

/// Unregister one of the caller's push devices.
#[utoipa::path(
    delete, path = crate::http::paths::push::DEVICE, tag = "push",
    params(("id" = Uuid, Path, description = "Device id")),
    responses((status = 204), (status = 401), (status = 404))
)]
pub async fn unregister_device(
    State(push): State<PushService>,
    caller: AuthSession,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let removed = push.unregister_device(caller.user.id, id).await?;
    if removed {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound)
    }
}

/// Get the caller's global push preference (default false).
#[utoipa::path(
    get, path = crate::http::paths::push::PREFERENCE, tag = "push",
    responses((status = 200, body = PushPreferenceResponse), (status = 401))
)]
pub async fn get_preference(
    State(push): State<PushService>,
    caller: AuthSession,
) -> AppResult<Json<PushPreferenceResponse>> {
    let pref = push.get_preference(caller.user.id).await?;
    Ok(Json(PushPreferenceResponse {
        push_enabled: pref.push_enabled,
        updated_at: pref.updated_at,
    }))
}

/// Set the caller's global push preference.
#[utoipa::path(
    put, path = crate::http::paths::push::PREFERENCE, tag = "push",
    request_body = UpdatePushPreferenceRequest,
    responses((status = 200, body = PushPreferenceResponse), (status = 401))
)]
pub async fn set_preference(
    State(push): State<PushService>,
    caller: AuthSession,
    Json(body): Json<UpdatePushPreferenceRequest>,
) -> AppResult<Json<PushPreferenceResponse>> {
    let pref = push
        .set_preference(caller.user.id, body.push_enabled)
        .await?;
    Ok(Json(PushPreferenceResponse {
        push_enabled: pref.push_enabled,
        updated_at: pref.updated_at,
    }))
}

fn to_response(d: crate::push::PushDevice) -> PushDeviceResponse {
    PushDeviceResponse {
        id: d.id,
        platform: d.platform,
        app_id: d.app_id,
        device_name: d.device_name,
        created_at: d.created_at,
        updated_at: d.updated_at,
        last_seen_at: d.last_seen_at,
        invalidated_at: d.invalidated_at,
    }
}
