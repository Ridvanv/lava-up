//! Requests and responses of the workspace settings API. Secrets are write-only: responses carry
//! whether one is set, where it comes from and its last four characters, never the value.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::model::SettingSource;
use crate::backup::model::BackupRun;

/// The workspace's name and colour (the "Lava Up Workspace" switcher).
#[derive(Debug, Serialize, ToSchema)]
pub struct WorkspaceProfileResponse {
    pub name: String,
    /// Lowercase `#rrggbb`.
    pub color: String,
    #[serde(with = "time::serde::rfc3339::option")]
    pub updated_at: Option<OffsetDateTime>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateWorkspaceProfileRequest {
    /// 1 to 80 characters.
    pub name: String,
    /// `#rrggbb`.
    pub color: String,
}

/// A secret's state; the value itself is never returned.
#[derive(Debug, Serialize, ToSchema)]
pub struct SecretState {
    pub set: bool,
    /// Last four characters of a secret saved in settings; `null` for env values.
    pub hint: Option<String>,
    pub source: Option<SettingSource>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SpaceRepoResponse {
    pub workspace_id: Uuid,
    pub workspace_name: String,
    pub repo_owner: String,
    pub repo_name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WebhookDeliveryResponse {
    pub id: Uuid,
    pub event: String,
    pub signature_ok: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub received_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub processed_at: Option<OffsetDateTime>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GitHubIntegrationResponse {
    /// A token is available, so branches can be created.
    pub connected: bool,
    pub token: SecretState,
    pub webhook_secret: SecretState,
    pub default_owner: Option<String>,
    pub default_repo: Option<String>,
    pub default_repo_source: Option<SettingSource>,
    /// Paste into the GitHub repository's webhook settings (content type `application/json`).
    pub webhook_url: String,
    /// Spaces that create branches in their own repository.
    pub space_repos: Vec<SpaceRepoResponse>,
    pub recent_deliveries: Vec<WebhookDeliveryResponse>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub updated_at: Option<OffsetDateTime>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OneDriveIntegrationResponse {
    /// Token and encryption key are available, so backups can run.
    pub connected: bool,
    pub access_token: SecretState,
    pub encryption_key: SecretState,
    pub folder: Option<String>,
    /// Hours between scheduled backups; 0 runs backups only on demand.
    pub interval_hours: i32,
    pub recent_runs: Vec<BackupRun>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub updated_at: Option<OffsetDateTime>,
}

/// Firebase Cloud Messaging. The service account JSON is write-only.
#[derive(Debug, Serialize, ToSchema)]
pub struct PushIntegrationResponse {
    /// Push is running: switched on, with a service account and a project.
    pub configured: bool,
    /// Whether push is switched on (a stored choice, else `FCM_ENABLED`).
    pub enabled: bool,
    pub enabled_source: SettingSource,
    pub project_id: Option<String>,
    pub project_id_source: Option<SettingSource>,
    pub service_account: SecretState,
    /// The service account in use, so admins can tell which one is stored.
    pub client_email: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub updated_at: Option<OffsetDateTime>,
}

/// Saves Firebase Cloud Messaging. Leaving `service_account_json` out keeps the stored one;
/// `clear_service_account` removes it (falling back to the environment). `project_id` is
/// replaced as given; empty uses the one in the service account.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateFcmRequest {
    pub enabled: Option<bool>,
    pub project_id: Option<String>,
    /// The Firebase service account key file's contents (Project settings, Service accounts).
    pub service_account_json: Option<String>,
    #[serde(default)]
    pub clear_service_account: bool,
}

/// Result of asking Google for an access token with the service account.
#[derive(Debug, Serialize, ToSchema)]
pub struct FcmTestResponse {
    pub ok: bool,
    pub project_id: Option<String>,
    pub message: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EmailIntegrationResponse {
    pub host: String,
    pub port: u16,
    /// `none`, `starttls` or `tls`.
    pub tls: String,
    /// The sender address invitations and resets come from.
    pub from: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct IntegrationsResponse {
    pub github: GitHubIntegrationResponse,
    pub onedrive: OneDriveIntegrationResponse,
    pub push: PushIntegrationResponse,
    pub email: EmailIntegrationResponse,
}

/// Saves the GitHub connection. A secret field left out keeps its stored value; `clear_*`
/// removes it (falling back to the environment). Owner and repository are replaced as given.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateGitHubRequest {
    pub token: Option<String>,
    #[serde(default)]
    pub clear_token: bool,
    pub webhook_secret: Option<String>,
    #[serde(default)]
    pub clear_webhook_secret: bool,
    pub default_owner: Option<String>,
    pub default_repo: Option<String>,
}

/// Saves the OneDrive backup. Secrets as for GitHub; folder and interval are replaced.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateOneDriveRequest {
    pub access_token: Option<String>,
    #[serde(default)]
    pub clear_access_token: bool,
    /// 32 bytes, base64 (`openssl rand -base64 32`). Keep a copy: restores need it.
    pub encryption_key: Option<String>,
    pub folder: Option<String>,
    /// 0 to 720.
    pub interval_hours: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SpaceRepoRequest {
    pub repo_owner: String,
    pub repo_name: String,
}

/// Result of checking the GitHub token against the GitHub API.
#[derive(Debug, Serialize, ToSchema)]
pub struct GitHubTestResponse {
    pub ok: bool,
    /// The account the token belongs to.
    pub login: Option<String>,
    /// Whether the default repository is reachable with the token (`null` without one).
    pub repo_access: Option<bool>,
    pub message: String,
}
