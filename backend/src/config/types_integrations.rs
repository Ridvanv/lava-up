use super::EncryptionKey;
use std::{fmt, path::PathBuf};

/// All fields optional; features disabled when unset.
#[derive(Clone, Default)]
pub struct GitHubConfig {
    /// Personal access token or GitHub App installation token for API calls.
    pub token: Option<String>,
    /// Shared secret for verifying webhook signatures (X-Hub-Signature-256).
    pub webhook_secret: Option<String>,
    /// Default repo owner/org for branch creation when not specified per request.
    pub default_owner: Option<String>,
    /// Default repo name for branch creation.
    pub default_repo: Option<String>,
}

impl fmt::Debug for GitHubConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GitHubConfig")
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .field(
                "webhook_secret",
                &self.webhook_secret.as_ref().map(|_| "<redacted>"),
            )
            .field("default_owner", &self.default_owner)
            .field("default_repo", &self.default_repo)
            .finish()
    }
}

impl GitHubConfig {
    pub fn is_configured(&self) -> bool {
        self.token.is_some()
    }
    pub fn has_webhook_secret(&self) -> bool {
        self.webhook_secret.is_some()
    }
}

/// Disabled when the access token is missing.
#[derive(Clone, Default)]
pub struct OneDriveBackupConfig {
    /// Microsoft Graph access token (app-provided; refresh flow out of scope).
    pub access_token: Option<String>,
    /// Target folder path in OneDrive, e.g. `/Backups/LavaUp`.
    pub folder: String,
    /// AES-256-GCM key for backup encryption at rest.
    pub encryption_key: Option<EncryptionKey>,
    /// Run scheduled backup every N hours. 0 disables schedule.
    pub interval_hours: u64,
}

impl fmt::Debug for OneDriveBackupConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OneDriveBackupConfig")
            .field(
                "access_token",
                &self.access_token.as_ref().map(|_| "<redacted>"),
            )
            .field("folder", &self.folder)
            .field(
                "encryption_key",
                &self.encryption_key.as_ref().map(|_| "<redacted>"),
            )
            .field("interval_hours", &self.interval_hours)
            .finish()
    }
}

impl OneDriveBackupConfig {
    pub fn is_configured(&self) -> bool {
        self.access_token.is_some() && self.encryption_key.is_some()
    }
}

/// FCM HTTP v1. Disabled unless explicitly enabled.
#[derive(Clone, Default)]
pub struct PushConfig {
    pub enabled: bool,
    pub service_account_file: Option<PathBuf>,
    pub project_id: Option<String>,
}

impl fmt::Debug for PushConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PushConfig")
            .field("enabled", &self.enabled)
            .field(
                "service_account_file",
                &self.service_account_file.as_ref().map(|_| "<redacted>"),
            )
            .field("project_id", &self.project_id)
            .finish()
    }
}

impl PushConfig {
    pub fn is_configured(&self) -> bool {
        self.enabled
            && self.service_account_file.is_some()
            && self
                .project_id
                .as_deref()
                .is_some_and(|v| !v.trim().is_empty())
    }
}
