//! Workspace settings: the profile, and the GitHub and OneDrive connections an admin saves from
//! the settings page. A stored value wins over the environment; an unset one falls back to it.

use std::sync::{Arc, OnceLock};

use sqlx::PgPool;
use uuid::Uuid;

mod ai;
mod fcm;
mod profile;
mod save;
mod space_repo;
mod status;

use super::{cipher::SettingsCipher, dto::SecretState, model::SettingSource, repository};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    config::{Config, EncryptionKey, GitHubConfig, OneDriveBackupConfig},
    error::{AppError, AppResult},
    push::PushService,
};

pub(super) const TOKEN: &str = "github.token";
pub(super) const WEBHOOK_SECRET: &str = "github.webhook_secret";
pub(super) const ONEDRIVE_TOKEN: &str = "onedrive.access_token";
pub(super) const ONEDRIVE_KEY: &str = "onedrive.encryption_key";
pub(super) const FCM_ACCOUNT: &str = "fcm.service_account";
pub(super) const MAX_SECRET: usize = 4096;

#[derive(Clone)]
pub struct SettingsService {
    pub(in crate::settings) db: PgPool,
    pub(in crate::settings) config: Arc<Config>,
    pub(super) cipher: SettingsCipher,
    pub(super) push: PushService,
    http: OnceLock<reqwest::Client>,
}

impl SettingsService {
    pub fn new(db: PgPool, config: Arc<Config>, push: PushService) -> Self {
        Self {
            cipher: SettingsCipher::new(&config.two_factor_key),
            db,
            config,
            push,
            http: OnceLock::new(),
        }
    }

    pub(super) fn http(&self) -> &reqwest::Client {
        self.http.get_or_init(|| {
            reqwest::Client::builder()
                .user_agent("lava-up")
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new())
        })
    }

    // ---- effective configuration, read by the GitHub and backup services ----

    /// GitHub settings as the integration uses them right now.
    pub async fn github(&self) -> AppResult<GitHubConfig> {
        let row = repository::github(&self.db).await?;
        let env = &self.config.github;
        let stored_repo = row.default_owner.is_some();
        Ok(GitHubConfig {
            token: self
                .secret(TOKEN, row.token_ciphertext.as_deref())?
                .or_else(|| env.token.clone()),
            webhook_secret: self
                .secret(WEBHOOK_SECRET, row.webhook_secret_ciphertext.as_deref())?
                .or_else(|| env.webhook_secret.clone()),
            default_owner: if stored_repo {
                row.default_owner
            } else {
                env.default_owner.clone()
            },
            default_repo: if stored_repo {
                row.default_repo
            } else {
                env.default_repo.clone()
            },
        })
    }

    /// The repository a space creates branches in, when it has its own.
    pub async fn space_repo(&self, workspace_id: Uuid) -> AppResult<Option<(String, String)>> {
        Ok(repository::space_repo(&self.db, workspace_id).await?)
    }

    /// OneDrive backup settings as the backup uses them right now.
    pub async fn onedrive(&self) -> AppResult<OneDriveBackupConfig> {
        let row = repository::onedrive(&self.db).await?;
        let env = &self.config.onedrive_backup;
        let key = match row.encryption_key_ciphertext.as_deref() {
            Some(stored) => Some(EncryptionKey::from_bytes(
                <[u8; 32]>::try_from(self.decrypt(ONEDRIVE_KEY, stored)?.as_slice()).map_err(
                    |_| AppError::Internal(anyhow::anyhow!("stored backup key is not 32 bytes")),
                )?,
            )),
            None => env.encryption_key.clone(),
        };
        Ok(OneDriveBackupConfig {
            access_token: self
                .secret(ONEDRIVE_TOKEN, row.access_token_ciphertext.as_deref())?
                .or_else(|| env.access_token.clone()),
            folder: row.folder.unwrap_or_else(|| env.folder.clone()),
            encryption_key: key,
            interval_hours: row
                .interval_hours
                .and_then(|hours| u64::try_from(hours).ok())
                .unwrap_or(env.interval_hours),
        })
    }

    // ---- helpers ----

    pub(super) fn secret_state(stored_hint: Option<&str>, env_set: bool) -> SecretState {
        match stored_hint {
            Some(value) => SecretState {
                set: true,
                hint: Some(value.to_owned()),
                source: Some(SettingSource::Workspace),
            },
            None if env_set => SecretState {
                set: true,
                hint: None,
                source: Some(SettingSource::Environment),
            },
            None => SecretState {
                set: false,
                hint: None,
                source: None,
            },
        }
    }

    pub(super) fn encrypt(&self, field: &str, value: &str) -> AppResult<Vec<u8>> {
        self.cipher
            .encrypt(field, value.as_bytes())
            .map_err(AppError::Internal)
    }

    pub(super) fn decrypt(&self, field: &str, stored: &[u8]) -> AppResult<Vec<u8>> {
        self.cipher
            .decrypt(field, stored)
            .map_err(AppError::Internal)
    }

    pub(super) fn secret(&self, field: &str, stored: Option<&[u8]>) -> AppResult<Option<String>> {
        stored
            .map(|bytes| {
                String::from_utf8(self.decrypt(field, bytes)?)
                    .map_err(|_| AppError::Internal(anyhow::anyhow!("stored {field} is not UTF-8")))
            })
            .transpose()
    }

    pub(super) async fn record(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        ctx: AuditContext,
        integration: &str,
        details: serde_json::Value,
    ) -> AppResult<()> {
        let mut details = details;
        if let Some(object) = details.as_object_mut() {
            object.insert("integration".into(), integration.into());
        }
        audit::repository::record(
            &mut **tx,
            &NewAuditEvent::instance(ctx, AuditAction::IntegrationSettingsUpdated)
                .with_details(details),
        )
        .await?;
        Ok(())
    }
}
