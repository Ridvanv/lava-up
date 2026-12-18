//! The integrations overview for the settings page, and the GitHub "Test connection" check.

use super::SettingsService;
use crate::{
    backup::repository as backups,
    config::SmtpTls,
    error::AppResult,
    settings::{
        dto::{
            EmailIntegrationResponse, GitHubIntegrationResponse, GitHubTestResponse,
            IntegrationsResponse, OneDriveIntegrationResponse, SpaceRepoResponse,
            WebhookDeliveryResponse,
        },
        model::SettingSource,
        repository,
    },
};

const RECENT: i64 = 8;

impl SettingsService {
    pub async fn integrations(&self) -> AppResult<IntegrationsResponse> {
        let config = &self.config;
        let github_row = repository::github(&self.db).await?;
        let github = self.github().await?;
        let onedrive_row = repository::onedrive(&self.db).await?;
        let onedrive = self.onedrive().await?;
        let repo_source = if github_row.default_owner.is_some() {
            Some(SettingSource::Workspace)
        } else if config.github.default_owner.is_some() {
            Some(SettingSource::Environment)
        } else {
            None
        };
        let key_source = if onedrive_row.encryption_key_ciphertext.is_some() {
            Some(SettingSource::Workspace)
        } else if config.onedrive_backup.encryption_key.is_some() {
            Some(SettingSource::Environment)
        } else {
            None
        };

        Ok(IntegrationsResponse {
            github: GitHubIntegrationResponse {
                connected: github.is_configured(),
                token: Self::secret_state(
                    github_row.token_hint.as_deref(),
                    config.github.token.is_some(),
                ),
                webhook_secret: Self::secret_state(
                    github_row.webhook_secret_hint.as_deref(),
                    config.github.webhook_secret.is_some(),
                ),
                default_owner: github.default_owner,
                default_repo: github.default_repo,
                default_repo_source: repo_source,
                webhook_url: format!("{}/api/v1/webhooks/github", config.public_url),
                space_repos: repository::space_repos(&self.db)
                    .await?
                    .into_iter()
                    .map(|row| SpaceRepoResponse {
                        workspace_id: row.workspace_id,
                        workspace_name: row.workspace_name,
                        repo_owner: row.repo_owner,
                        repo_name: row.repo_name,
                    })
                    .collect(),
                recent_deliveries: repository::recent_deliveries(&self.db, RECENT)
                    .await?
                    .into_iter()
                    .map(|row| WebhookDeliveryResponse {
                        id: row.id,
                        event: row.event,
                        signature_ok: row.signature_ok,
                        received_at: row.received_at,
                        processed_at: row.processed_at,
                        error: row.error,
                    })
                    .collect(),
                updated_at: github_row.updated_at,
            },
            onedrive: OneDriveIntegrationResponse {
                connected: onedrive.is_configured(),
                access_token: Self::secret_state(
                    onedrive_row.access_token_hint.as_deref(),
                    config.onedrive_backup.access_token.is_some(),
                ),
                encryption_key: crate::settings::dto::SecretState {
                    set: key_source.is_some(),
                    hint: None,
                    source: key_source,
                },
                folder: Some(onedrive.folder).filter(|folder| !folder.trim().is_empty()),
                interval_hours: i32::try_from(onedrive.interval_hours).unwrap_or(i32::MAX),
                recent_runs: backups::list_runs(&self.db, RECENT).await?,
                updated_at: onedrive_row.updated_at,
            },
            push: self.push_status().await?,
            email: EmailIntegrationResponse {
                host: config.smtp.host.clone(),
                port: config.smtp.port,
                tls: match config.smtp.tls {
                    SmtpTls::None => "none",
                    SmtpTls::StartTls => "starttls",
                    SmtpTls::Tls => "tls",
                }
                .to_owned(),
                from: config.smtp.from.to_string(),
            },
        })
    }

    /// Calls GitHub with the effective token: who it belongs to, and whether it reaches the
    /// default repository. Never fails the request: problems come back in `message`.
    pub async fn test_github(&self) -> AppResult<GitHubTestResponse> {
        let github = self.github().await?;
        let Some(token) = github.token.as_deref() else {
            return Ok(GitHubTestResponse {
                ok: false,
                login: None,
                repo_access: None,
                message: "No token is set.".into(),
            });
        };
        let user = self
            .http()
            .get("https://api.github.com/user")
            .bearer_auth(token)
            .header("accept", "application/vnd.github+json")
            .send()
            .await;
        let login = match user {
            Ok(response) if response.status().is_success() => response
                .json::<serde_json::Value>()
                .await
                .ok()
                .and_then(|body| {
                    body.get("login")
                        .and_then(|login| login.as_str().map(str::to_owned))
                }),
            Ok(response) => {
                return Ok(GitHubTestResponse {
                    ok: false,
                    login: None,
                    repo_access: None,
                    message: format!("GitHub refused the token ({}).", response.status()),
                });
            }
            Err(_) => {
                return Ok(GitHubTestResponse {
                    ok: false,
                    login: None,
                    repo_access: None,
                    message: "GitHub could not be reached.".into(),
                });
            }
        };
        let repo_access = match (
            github.default_owner.as_deref(),
            github.default_repo.as_deref(),
        ) {
            (Some(owner), Some(repo)) => Some(
                self.http()
                    .get(format!("https://api.github.com/repos/{owner}/{repo}"))
                    .bearer_auth(token)
                    .header("accept", "application/vnd.github+json")
                    .send()
                    .await
                    .is_ok_and(|response| response.status().is_success()),
            ),
            _ => None,
        };
        let message = match repo_access {
            Some(false) => {
                "Token works, but the default repository is not reachable with it.".to_owned()
            }
            _ => format!(
                "Connected as {}.",
                login.as_deref().unwrap_or("an unknown account")
            ),
        };
        Ok(GitHubTestResponse {
            ok: repo_access != Some(false),
            login,
            repo_access,
            message,
        })
    }
}
