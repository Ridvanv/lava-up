//! Saving the GitHub and OneDrive connections.

use super::{MAX_SECRET, ONEDRIVE_KEY, ONEDRIVE_TOKEN, SettingsService, TOKEN, WEBHOOK_SECRET};
use crate::{
    audit::AuditContext,
    error::{AppError, AppResult},
    settings::{
        cipher::hint,
        dto::{UpdateGitHubRequest, UpdateOneDriveRequest},
        model::valid_repo_part,
        repository::{self, GitHubRow, OneDriveRow},
    },
};
use base64::{Engine, engine::general_purpose::STANDARD};

impl SettingsService {
    pub async fn update_github(
        &self,
        ctx: AuditContext,
        req: UpdateGitHubRequest,
    ) -> AppResult<()> {
        let mut row = repository::github(&self.db).await?;
        if req.clear_token {
            (row.token_ciphertext, row.token_hint) = (None, None);
        }
        if let Some(token) = present(req.token.as_deref(), "token")? {
            (row.token_ciphertext, row.token_hint) =
                (Some(self.encrypt(TOKEN, token)?), Some(hint(token)));
        }
        if req.clear_webhook_secret {
            (row.webhook_secret_ciphertext, row.webhook_secret_hint) = (None, None);
        }
        if let Some(secret) = present(req.webhook_secret.as_deref(), "webhook_secret")? {
            row.webhook_secret_ciphertext = Some(self.encrypt(WEBHOOK_SECRET, secret)?);
            row.webhook_secret_hint = Some(hint(secret));
        }
        let owner = trimmed(req.default_owner.as_deref());
        let repo = trimmed(req.default_repo.as_deref());
        if let Some(owner) = owner.as_deref()
            && !valid_repo_part(owner, 39)
        {
            return Err(AppError::field(
                "default_owner",
                "is not a GitHub user or organisation name",
            ));
        }
        if let Some(repo) = repo.as_deref() {
            if owner.is_none() {
                return Err(AppError::field(
                    "default_owner",
                    "is required with a repository",
                ));
            }
            if !valid_repo_part(repo, 100) {
                return Err(AppError::field(
                    "default_repo",
                    "is not a GitHub repository name",
                ));
            }
        }
        (row.default_owner, row.default_repo) = (owner, repo);
        self.save_github(ctx, &row, "github").await
    }

    /// Disconnect: every GitHub value saved in settings is removed (env values still apply).
    pub async fn clear_github(&self, ctx: AuditContext) -> AppResult<()> {
        self.save_github(ctx, &GitHubRow::default(), "github_disconnected")
            .await
    }

    async fn save_github(&self, ctx: AuditContext, row: &GitHubRow, what: &str) -> AppResult<()> {
        let mut tx = self.db.begin().await?;
        repository::save_github(&mut *tx, row, ctx.actor_id).await?;
        self.record(&mut tx, ctx, what, serde_json::json!({
            "token_set": row.token_hint.is_some(),
            "webhook_secret_set": row.webhook_secret_hint.is_some(),
            "default_repo": row.default_owner.as_ref().map(|owner| format!("{owner}/{}", row.default_repo.as_deref().unwrap_or("*"))),
        }))
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn update_onedrive(
        &self,
        ctx: AuditContext,
        req: UpdateOneDriveRequest,
    ) -> AppResult<()> {
        let mut row = repository::onedrive(&self.db).await?;
        if req.clear_access_token {
            (row.access_token_ciphertext, row.access_token_hint) = (None, None);
        }
        if let Some(token) = present(req.access_token.as_deref(), "access_token")? {
            row.access_token_ciphertext = Some(self.encrypt(ONEDRIVE_TOKEN, token)?);
            row.access_token_hint = Some(hint(token));
        }
        if let Some(key) = present(req.encryption_key.as_deref(), "encryption_key")? {
            let bytes = STANDARD
                .decode(key)
                .ok()
                .filter(|bytes| bytes.len() == 32)
                .ok_or_else(|| AppError::field("encryption_key", "must be 32 bytes, base64"))?;
            row.encryption_key_ciphertext = Some(
                self.cipher
                    .encrypt(ONEDRIVE_KEY, &bytes)
                    .map_err(AppError::Internal)?,
            );
        }
        row.folder = trimmed(req.folder.as_deref());
        if let Some(folder) = row.folder.as_deref()
            && (!folder.starts_with('/') || folder.chars().count() > 400)
        {
            return Err(AppError::field(
                "folder",
                "must start with / (e.g. /Backups/LavaUp)",
            ));
        }
        if let Some(hours) = req.interval_hours
            && !(0..=720).contains(&hours)
        {
            return Err(AppError::field(
                "interval_hours",
                "must be between 0 and 720",
            ));
        }
        row.interval_hours = req.interval_hours;
        self.save_onedrive(ctx, &row, "onedrive").await
    }

    pub async fn clear_onedrive(&self, ctx: AuditContext) -> AppResult<()> {
        self.save_onedrive(ctx, &OneDriveRow::default(), "onedrive_disconnected")
            .await
    }

    async fn save_onedrive(
        &self,
        ctx: AuditContext,
        row: &OneDriveRow,
        what: &str,
    ) -> AppResult<()> {
        let mut tx = self.db.begin().await?;
        repository::save_onedrive(&mut *tx, row, ctx.actor_id).await?;
        self.record(
            &mut tx,
            ctx,
            what,
            serde_json::json!({
                "access_token_set": row.access_token_hint.is_some(),
                "encryption_key_set": row.encryption_key_ciphertext.is_some(),
                "folder": row.folder,
                "interval_hours": row.interval_hours,
            }),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }
}

/// A non-empty, trimmed secret from a request; refuses absurd sizes.
fn present<'a>(value: Option<&'a str>, field: &'static str) -> AppResult<Option<&'a str>> {
    match value.map(str::trim) {
        None | Some("") => Ok(None),
        Some(value) if value.len() > MAX_SECRET => Err(AppError::field(field, "is too long")),
        Some(value) => Ok(Some(value)),
    }
}

fn trimmed(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}
