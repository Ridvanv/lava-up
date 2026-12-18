//! Workspace settings endpoints. Reading the profile needs a session; everything else is for
//! admins (`users.manage`), like backups.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    SettingsService,
    dto::{
        FcmTestResponse, GitHubTestResponse, IntegrationsResponse, SpaceRepoRequest,
        UpdateFcmRequest, UpdateGitHubRequest, UpdateOneDriveRequest,
        UpdateWorkspaceProfileRequest, WorkspaceProfileResponse,
    },
    repository::ProfileRow,
};
use crate::{
    audit::AuditContext,
    auth::{AuthSession, Authorized, require::ManageUsers},
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths::settings as path,
    },
};

type Admin = Authorized<ManageUsers>;

fn profile_response(row: ProfileRow) -> WorkspaceProfileResponse {
    let saved = row.updated_at != time::OffsetDateTime::UNIX_EPOCH;
    WorkspaceProfileResponse {
        name: row.name,
        color: row.color,
        updated_at: saved.then_some(row.updated_at),
    }
}

/// The workspace's name and colour.
#[utoipa::path(get, path = path::PROFILE, tag = "settings",
    responses((status = 200, body = WorkspaceProfileResponse), (status = 401)))]
pub async fn profile(
    State(settings): State<SettingsService>,
    _caller: AuthSession,
) -> AppResult<Json<WorkspaceProfileResponse>> {
    Ok(Json(profile_response(settings.profile().await?)))
}

/// Renames or recolours the workspace.
#[utoipa::path(put, path = path::PROFILE, tag = "settings", request_body = UpdateWorkspaceProfileRequest,
    responses((status = 200, body = WorkspaceProfileResponse), (status = 401), (status = 403), (status = 422)))]
pub async fn update_profile(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
    ApiJson(body): ApiJson<UpdateWorkspaceProfileRequest>,
) -> AppResult<Json<WorkspaceProfileResponse>> {
    let ctx = AuditContext::user(caller.session.user.id, &client);
    let row = settings.save_profile(ctx, &body.name, &body.color).await?;
    Ok(Json(profile_response(row)))
}

/// Every integration's state. Secrets are never returned, only whether they are set.
#[utoipa::path(get, path = path::INTEGRATIONS, tag = "settings",
    responses((status = 200, body = IntegrationsResponse), (status = 401), (status = 403)))]
pub async fn integrations(
    State(settings): State<SettingsService>,
    _caller: Admin,
) -> AppResult<Json<IntegrationsResponse>> {
    Ok(Json(settings.integrations().await?))
}

/// Saves the GitHub connection (token, webhook secret, default repository).
#[utoipa::path(put, path = path::GITHUB, tag = "settings", request_body = UpdateGitHubRequest,
    responses((status = 204), (status = 401), (status = 403), (status = 422)))]
pub async fn update_github(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
    ApiJson(body): ApiJson<UpdateGitHubRequest>,
) -> AppResult<StatusCode> {
    let ctx = AuditContext::user(caller.session.user.id, &client);
    settings.update_github(ctx, body).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes every GitHub value saved in settings (environment variables still apply).
#[utoipa::path(delete, path = path::GITHUB, tag = "settings",
    responses((status = 204), (status = 401), (status = 403)))]
pub async fn disconnect_github(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
) -> AppResult<StatusCode> {
    settings
        .clear_github(AuditContext::user(caller.session.user.id, &client))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Checks the token against GitHub and whether it reaches the default repository.
#[utoipa::path(post, path = path::GITHUB_TEST, tag = "settings",
    responses((status = 200, body = GitHubTestResponse), (status = 401), (status = 403)))]
pub async fn test_github(
    State(settings): State<SettingsService>,
    _caller: Admin,
) -> AppResult<Json<GitHubTestResponse>> {
    Ok(Json(settings.test_github().await?))
}

/// Saves the OneDrive backup (access token, encryption key, folder, schedule).
#[utoipa::path(put, path = path::ONEDRIVE, tag = "settings", request_body = UpdateOneDriveRequest,
    responses((status = 204), (status = 401), (status = 403), (status = 422)))]
pub async fn update_onedrive(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
    ApiJson(body): ApiJson<UpdateOneDriveRequest>,
) -> AppResult<StatusCode> {
    let ctx = AuditContext::user(caller.session.user.id, &client);
    settings.update_onedrive(ctx, body).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes every OneDrive value saved in settings (environment variables still apply).
#[utoipa::path(delete, path = path::ONEDRIVE, tag = "settings",
    responses((status = 204), (status = 401), (status = 403)))]
pub async fn disconnect_onedrive(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
) -> AppResult<StatusCode> {
    settings
        .clear_onedrive(AuditContext::user(caller.session.user.id, &client))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Saves Firebase Cloud Messaging (service account, project, on/off); push reloads at once.
#[utoipa::path(put, path = path::FCM, tag = "settings", request_body = UpdateFcmRequest,
    responses((status = 204), (status = 401), (status = 403), (status = 422)))]
pub async fn update_fcm(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
    ApiJson(body): ApiJson<UpdateFcmRequest>,
) -> AppResult<StatusCode> {
    let ctx = AuditContext::user(caller.session.user.id, &client);
    settings.update_fcm(ctx, body).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes every FCM value saved in settings (environment variables still apply).
#[utoipa::path(delete, path = path::FCM, tag = "settings",
    responses((status = 204), (status = 401), (status = 403)))]
pub async fn disconnect_fcm(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
) -> AppResult<StatusCode> {
    settings
        .clear_fcm(AuditContext::user(caller.session.user.id, &client))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Asks Google for an access token with the service account.
#[utoipa::path(post, path = path::FCM_TEST, tag = "settings",
    responses((status = 200, body = FcmTestResponse), (status = 401), (status = 403)))]
pub async fn test_fcm(
    State(settings): State<SettingsService>,
    _caller: Admin,
) -> AppResult<Json<FcmTestResponse>> {
    Ok(Json(settings.test_fcm().await?))
}

/// Makes a space create branches in its own repository instead of the workspace default.
#[utoipa::path(put, path = path::SPACE_REPO, tag = "settings", request_body = SpaceRepoRequest,
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 401), (status = 403), (status = 404), (status = 422)))]
pub async fn set_space_repo(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<SpaceRepoRequest>,
) -> AppResult<StatusCode> {
    let ctx = AuditContext::user(caller.session.user.id, &client);
    settings
        .set_space_repo(ctx, id, &body.repo_owner, &body.repo_name)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The space goes back to the workspace's default repository.
#[utoipa::path(delete, path = path::SPACE_REPO, tag = "settings",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 401), (status = 403)))]
pub async fn clear_space_repo(
    State(settings): State<SettingsService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    settings
        .clear_space_repo(AuditContext::user(caller.session.user.id, &client), id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
