use super::model::BackupRun;
use crate::{
    auth::{Authorized, require::ManageUsers},
    error::AppResult,
    http::{extract::ClientInfo, paths},
    state::AppState,
};
use axum::{Json, extract::State, http::StatusCode};

#[utoipa::path(get, path = paths::backup::ONEDRIVE_RUNS, tag = "backup", responses((status=200, body=Vec<BackupRun>),(status=403)))]
pub async fn list_runs(
    State(state): State<AppState>,
    _caller: Authorized<ManageUsers>,
) -> AppResult<Json<Vec<BackupRun>>> {
    Ok(Json(state.onedrive_backup.list_runs(50).await?))
}

#[utoipa::path(post, path = paths::backup::ONEDRIVE_TRIGGER, tag = "backup", responses((status=202),(status=403),(status=409),(status=503)))]
pub async fn trigger(
    State(state): State<AppState>,
    caller: Authorized<ManageUsers>,
    client: ClientInfo,
) -> AppResult<StatusCode> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    state.onedrive_backup.trigger_manual(ctx).await?;
    Ok(StatusCode::ACCEPTED)
}
