//! The GitHub repository a space creates branches in.

use uuid::Uuid;

use super::SettingsService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    settings::{model::valid_repo_part, repository},
};

impl SettingsService {
    pub async fn set_space_repo(
        &self,
        ctx: AuditContext,
        workspace_id: Uuid,
        owner: &str,
        repo: &str,
    ) -> AppResult<()> {
        let (owner, repo) = (owner.trim(), repo.trim());
        if !valid_repo_part(owner, 39) {
            return Err(AppError::field(
                "repo_owner",
                "is not a GitHub user or organisation name",
            ));
        }
        if !valid_repo_part(repo, 100) {
            return Err(AppError::field(
                "repo_name",
                "is not a GitHub repository name",
            ));
        }
        let mut tx = self.db.begin().await?;
        repository::set_space_repo(&mut *tx, workspace_id, owner, repo, ctx.actor_id)
            .await
            .map_err(|error| {
                if crate::db::is_foreign_key_violation(
                    &error,
                    "github_space_repos_workspace_id_fkey",
                ) {
                    AppError::NotFound
                } else {
                    error.into()
                }
            })?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(ctx, AuditAction::IntegrationSettingsUpdated, workspace_id)
                .with_details(serde_json::json!({ "integration": "github_space_repo", "repo": format!("{owner}/{repo}") })),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn clear_space_repo(&self, ctx: AuditContext, workspace_id: Uuid) -> AppResult<()> {
        let mut tx = self.db.begin().await?;
        repository::clear_space_repo(&mut *tx, workspace_id).await?;
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_workspace(
                ctx,
                AuditAction::IntegrationSettingsUpdated,
                workspace_id,
            )
            .with_details(serde_json::json!({ "integration": "github_space_repo", "repo": null })),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
