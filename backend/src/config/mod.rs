//! Application configuration, loaded from environment variables and validated at startup.
//!
//! All problems are collected and reported together so a misconfigured deployment
//! fails fast with one clear error message. Secrets are redacted from `Debug` output.

mod load;
mod reader;
mod storage;
mod types;
mod types_integrations;

#[cfg(test)]
mod tests;

use std::{fmt, net::IpAddr};

pub use storage::{AttachmentLimits, StorageConfig};
pub use types::{DevAdmin, EncryptionKey, Environment, SessionConfig, SmtpConfig, SmtpTls};
pub use types_integrations::{GitHubConfig, OneDriveBackupConfig, PushConfig};

#[derive(Clone)]
pub struct Config {
    pub environment: Environment,
    pub host: IpAddr,
    pub port: u16,
    pub database_url: String,
    pub database_max_connections: u32,
    /// Redis for the shared cache and rate limits. The app keeps working without it.
    pub redis_url: String,
    /// Base URL of the web app, used to build links in emails (no trailing slash).
    pub public_url: String,
    /// Trust `X-Forwarded-For` from a reverse proxy to determine the client IP.
    pub trust_proxy: bool,
    pub session: SessionConfig,
    pub smtp: SmtpConfig,
    /// Encrypts TOTP secrets at rest. Changing it makes existing 2FA enrollments unreadable.
    pub two_factor_key: EncryptionKey,
    /// Development only: an admin account created at startup if it does not exist.
    pub dev_admin: Option<DevAdmin>,
    /// Where attachment contents are stored.
    pub storage: StorageConfig,
    pub attachments: AttachmentLimits,
    /// Optional; features disabled when unset.
    pub github: GitHubConfig,
    /// Optional; backup disabled when unset.
    pub onedrive_backup: OneDriveBackupConfig,
    /// Optional; disabled when unset/disabled.
    pub push: PushConfig,
}

#[derive(Debug, thiserror::Error)]
#[error("invalid configuration:\n  - {}", .0.join("\n  - "))]
pub struct ConfigError(pub Vec<String>);

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Builds the config from an arbitrary key lookup. Used directly by tests.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        load::load(get)
    }

    pub fn is_production(&self) -> bool {
        self.environment == Environment::Production
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Config")
            .field("environment", &self.environment)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("database_url", &"<redacted>")
            .field("database_max_connections", &self.database_max_connections)
            .field("redis_url", &"<redacted>")
            .field("public_url", &self.public_url)
            .field("trust_proxy", &self.trust_proxy)
            .field("session", &self.session)
            .field("smtp", &self.smtp)
            .field("two_factor_key", &self.two_factor_key)
            .field("dev_admin", &self.dev_admin)
            .field("storage", &self.storage)
            .field("attachments", &self.attachments)
            .field("github", &self.github)
            .field("onedrive_backup", &self.onedrive_backup)
            .field("push", &self.push)
            .finish()
    }
}
