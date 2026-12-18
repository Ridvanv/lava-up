//! Firebase Cloud Messaging: saved from the settings page like GitHub and OneDrive. A stored
//! service account wins over `FCM_SERVICE_ACCOUNT_FILE`; saving reloads push without a restart.

use std::sync::Arc;

use super::{FCM_ACCOUNT, SettingsService};
use crate::{
    audit::AuditContext,
    error::{AppError, AppResult},
    integrations::fcm::{FCM_ENDPOINT, FcmProvider, ServiceAccount},
    settings::{
        dto::{FcmTestResponse, PushIntegrationResponse, SecretState, UpdateFcmRequest},
        model::SettingSource,
        repository::{self, FcmRow},
    },
};

/// A service account JSON is about 2.4 KB; anything far larger is not one.
const MAX_ACCOUNT_JSON: usize = 16 * 1024;

/// Push as it runs right now, and where each part comes from.
struct EffectiveFcm {
    enabled: bool,
    account: Option<ServiceAccount>,
    account_source: Option<SettingSource>,
    project_id: Option<String>,
    project_source: Option<SettingSource>,
}

impl SettingsService {
    async fn fcm(&self) -> AppResult<(FcmRow, EffectiveFcm)> {
        let row = repository::fcm(&self.db).await?;
        let env = &self.config.push;
        let stored = match row.service_account_ciphertext.as_deref() {
            Some(bytes) => {
                let raw = String::from_utf8(self.decrypt(FCM_ACCOUNT, bytes)?).map_err(|_| {
                    AppError::Internal(anyhow::anyhow!("stored FCM account is not UTF-8"))
                })?;
                Some(ServiceAccount::from_json(&raw).map_err(AppError::Internal)?)
            }
            None => None,
        };
        let (account, account_source) = match stored {
            Some(account) => (Some(account), Some(SettingSource::Workspace)),
            None => match env.service_account_file.as_deref() {
                Some(path) => (
                    std::fs::read_to_string(path)
                        .ok()
                        .and_then(|raw| ServiceAccount::from_json(&raw).ok()),
                    Some(SettingSource::Environment),
                ),
                None => (None, None),
            },
        };
        let (project_id, project_source) = if let Some(id) = row.project_id.clone() {
            (Some(id), Some(SettingSource::Workspace))
        } else if let Some(id) = account
            .as_ref()
            .filter(|_| account_source == Some(SettingSource::Workspace))
            .and_then(|account| account.project_id.clone())
        {
            (Some(id), Some(SettingSource::Workspace))
        } else if let Some(id) = env.project_id.clone().filter(|id| !id.trim().is_empty()) {
            (Some(id), Some(SettingSource::Environment))
        } else {
            (
                account
                    .as_ref()
                    .and_then(|account| account.project_id.clone()),
                account_source,
            )
        };
        let effective = EffectiveFcm {
            enabled: row.enabled.unwrap_or(env.enabled),
            account,
            account_source,
            project_id,
            project_source,
        };
        Ok((row, effective))
    }

    fn provider(effective: &EffectiveFcm) -> AppResult<Option<Arc<FcmProvider>>> {
        match (effective.account.clone(), effective.project_id.clone()) {
            (Some(account), Some(project_id)) => {
                FcmProvider::new(account, project_id, FCM_ENDPOINT)
                    .map(|provider| Some(Arc::new(provider)))
                    .map_err(AppError::Internal)
            }
            _ => Ok(None),
        }
    }

    /// Applies the effective FCM configuration to the running push service.
    pub async fn reload_push(&self) -> AppResult<()> {
        let (_, effective) = self.fcm().await?;
        self.push
            .apply(Self::provider(&effective)?, effective.enabled);
        Ok(())
    }

    pub(super) async fn push_status(&self) -> AppResult<PushIntegrationResponse> {
        let (row, effective) = self.fcm().await?;
        Ok(PushIntegrationResponse {
            configured: self.push.is_enabled(),
            enabled: effective.enabled,
            enabled_source: if row.enabled.is_some() {
                SettingSource::Workspace
            } else {
                SettingSource::Environment
            },
            project_id: effective.project_id,
            project_id_source: effective.project_source,
            service_account: SecretState {
                set: effective.account_source.is_some(),
                hint: None,
                source: effective.account_source,
            },
            client_email: effective
                .account
                .as_ref()
                .map(|account| account.client_email.clone()),
            updated_at: row.updated_at,
        })
    }

    pub async fn update_fcm(&self, ctx: AuditContext, req: UpdateFcmRequest) -> AppResult<()> {
        let mut row = repository::fcm(&self.db).await?;
        if req.clear_service_account {
            (row.service_account_ciphertext, row.client_email) = (None, None);
        }
        let mut account_project = None;
        if let Some(raw) = req
            .service_account_json
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            if raw.len() > MAX_ACCOUNT_JSON {
                return Err(AppError::field(
                    "service_account_json",
                    "is too long for a service account",
                ));
            }
            let account = ServiceAccount::from_json(raw).map_err(|error| {
                AppError::field(
                    "service_account_json",
                    format!("is not a usable service account: {error}"),
                )
            })?;
            account_project = account.project_id.clone();
            row.service_account_ciphertext = Some(self.encrypt(FCM_ACCOUNT, raw)?);
            row.client_email = Some(account.client_email);
        }
        let project_id = req
            .project_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_owned);
        if let Some(id) = project_id.as_deref()
            && !valid_project_id(id)
        {
            return Err(AppError::field(
                "project_id",
                "must be a Firebase project ID (lowercase letters, digits and hyphens)",
            ));
        }
        // A project ID equal to the account's own is not pinned, so a new account brings its own.
        row.project_id = project_id.filter(|id| account_project.as_deref() != Some(id.as_str()));
        if let Some(enabled) = req.enabled {
            row.enabled = Some(enabled);
        }
        self.save_fcm(ctx, &row, "fcm").await
    }

    /// Removes every FCM value saved in settings (environment variables still apply).
    pub async fn clear_fcm(&self, ctx: AuditContext) -> AppResult<()> {
        self.save_fcm(ctx, &FcmRow::default(), "fcm_disconnected")
            .await
    }

    async fn save_fcm(&self, ctx: AuditContext, row: &FcmRow, what: &str) -> AppResult<()> {
        let mut tx = self.db.begin().await?;
        repository::save_fcm(&mut *tx, row, ctx.actor_id).await?;
        self.record(
            &mut tx,
            ctx,
            what,
            serde_json::json!({
                "enabled": row.enabled,
                "project_id": row.project_id,
                "service_account": row.client_email,
            }),
        )
        .await?;
        tx.commit().await?;
        self.reload_push().await
    }

    /// Asks Google for an access token with the effective service account. Never fails the
    /// request: problems come back in `message`.
    pub async fn test_fcm(&self) -> AppResult<FcmTestResponse> {
        let (_, effective) = self.fcm().await?;
        let fail = |message: &str| FcmTestResponse {
            ok: false,
            project_id: effective.project_id.clone(),
            message: message.to_owned(),
        };
        if effective.account.is_none() {
            return Ok(fail("No service account is set."));
        }
        let Some(provider) = Self::provider(&effective)? else {
            return Ok(fail(
                "No project ID: add one, or use a service account JSON that names its project.",
            ));
        };
        if provider.check().await.is_err() {
            return Ok(fail(
                "Google refused the service account, or could not be reached.",
            ));
        }
        let message = if effective.enabled {
            format!(
                "Google accepted the service account for {}.",
                provider.project_id()
            )
        } else {
            format!(
                "Google accepted the service account for {}. Push is switched off.",
                provider.project_id()
            )
        };
        Ok(FcmTestResponse {
            ok: true,
            project_id: Some(provider.project_id().to_owned()),
            message,
        })
    }
}

/// Firebase project IDs: 6 to 30 lowercase letters, digits and hyphens (older ones may be longer).
fn valid_project_id(id: &str) -> bool {
    (4..=100).contains(&id.len())
        && id.chars().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == ':' || c == '.'
        })
}

#[cfg(test)]
mod tests {
    use super::valid_project_id;

    #[test]
    fn project_ids() {
        assert!(valid_project_id("lava-up-prod"));
        assert!(valid_project_id("example.com:lava-up"));
        assert!(!valid_project_id("Lava Up"));
        assert!(!valid_project_id("ab"));
    }
}
