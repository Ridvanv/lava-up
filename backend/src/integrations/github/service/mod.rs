mod branch;
mod github_api;
mod helpers;
mod webhook;
mod webhook_parse;

use std::sync::OnceLock;

use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::CreateBranchRequest,
    model::{GitHubRefType, TaskGitHubLink},
    repository,
};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    settings::SettingsService,
    tasks::{self, model::NewActivity},
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct GitHubService {
    db: PgPool,
    settings: SettingsService,
    tasks: tasks::TaskService,
    http: OnceLock<reqwest::Client>,
}

impl GitHubService {
    pub fn new(db: PgPool, settings: SettingsService, tasks: tasks::TaskService) -> Self {
        Self {
            db,
            settings,
            tasks,
            http: OnceLock::new(),
        }
    }

    fn http(&self) -> &reqwest::Client {
        self.http.get_or_init(|| {
            reqwest::Client::builder()
                .user_agent("lava-up")
                .build()
                .unwrap_or_else(|_| reqwest::Client::new())
        })
    }

    /// The GitHub settings in effect: saved in workspace settings, else the environment.
    async fn config(&self) -> AppResult<crate::config::GitHubConfig> {
        self.settings.github().await
    }

    pub async fn list_task_links(
        &self,
        viewer: Viewer,
        task_id: Uuid,
    ) -> AppResult<Vec<TaskGitHubLink>> {
        self.tasks.get(viewer, task_id).await?;
        Ok(repository::list_for_task(&self.db, task_id).await?)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "one argument per stored column or request part"
    )]
    pub async fn create_task_link(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        task_id: Uuid,
        repo_owner: String,
        repo_name: String,
        ref_type: GitHubRefType,
        ref_name: String,
        ref_url: Option<String>,
        external_id: Option<String>,
    ) -> AppResult<TaskGitHubLink> {
        let task = self.tasks.get(viewer, task_id).await?;
        let (owner, repo, name) = helpers::normalize_repo_ref(&repo_owner, &repo_name, &ref_name)?;
        let url = helpers::normalize_url(ref_url.as_deref())?;
        let ext = external_id
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        let mut tx = self.db.begin().await?;
        let link = repository::insert_link(
            &mut *tx,
            Uuid::now_v7(),
            task.id,
            task.workspace_id,
            &owner,
            &repo,
            ref_type,
            &name,
            url.as_deref(),
            ext.as_deref(),
            ctx.actor_id,
        )
        .await?;
        let audit_action = if ref_type == GitHubRefType::Branch {
            AuditAction::GitHubBranchLinked
        } else {
            AuditAction::GitHubWebhookReceived
        };
        audit::repository::record(&mut *tx, &NewAuditEvent::for_workspace(ctx, audit_action, task.workspace_id).with_details(serde_json::json!({"task_id":task.id,"link_id":link.id,"ref_type":ref_type.as_str(),"repo":format!("{owner}/{repo}"),"ref_name":name}))).await?;
        let activity_kind = match ref_type {
            GitHubRefType::Branch => tasks::model::ActivityKind::BranchLinked,
            GitHubRefType::PullRequest => tasks::model::ActivityKind::GitHubPrLinked,
            GitHubRefType::Commit => tasks::model::ActivityKind::GitHubCommitLinked,
        };
        tasks::repository::activity::record(&mut *tx, task.id, ctx.actor_id, &NewActivity::new(activity_kind, serde_json::json!({"repo":format!("{owner}/{repo}"),"ref_type":ref_type.as_str(),"ref_name":name,"url":url}))).await?;
        tx.commit().await?;
        Ok(link)
    }

    pub async fn delete_task_link(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        task_id: Uuid,
        link_id: Uuid,
    ) -> AppResult<()> {
        let Some(link) = repository::find(&self.db, link_id).await? else {
            return Err(AppError::NotFound);
        };
        if link.task_id != task_id {
            return Err(AppError::NotFound);
        }
        let task = self.tasks.get(viewer, task_id).await?;
        let mut tx = self.db.begin().await?;
        repository::delete(&mut *tx, link_id).await?;
        audit::repository::record(&mut *tx, &NewAuditEvent::for_workspace(ctx, AuditAction::GitHubBranchUnlinked, task.workspace_id).with_details(serde_json::json!({"task_id":task.id,"link_id":link_id,"ref_type":link.ref_type,"repo":format!("{}/{}",link.repo_owner,link.repo_name),"ref_name":link.ref_name}))).await?;
        if link.ref_type == "branch" {
            tasks::repository::activity::record(&mut *tx, task.id, ctx.actor_id, &NewActivity::new(tasks::model::ActivityKind::BranchUnlinked, serde_json::json!({"repo":format!("{}/{}",link.repo_owner,link.repo_name),"ref_name":link.ref_name}))).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn handle_webhook(
        &self,
        delivery_id: &str,
        event: &str,
        signature: Option<&str>,
        body: &[u8],
    ) -> AppResult<()> {
        webhook::handle_webhook(self, delivery_id, event, signature, body).await
    }
}
