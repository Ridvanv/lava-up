//! Creating a branch on GitHub for a task and linking it.

use super::*;

impl GitHubService {
    pub async fn create_branch(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        task_id: Uuid,
        req: CreateBranchRequest,
    ) -> AppResult<TaskGitHubLink> {
        let task = self.tasks.get(viewer, task_id).await?;
        let config = self.config().await?;
        if !config.is_configured() {
            return Err(AppError::conflict(
                "GitHub is not connected (Workspace settings › Integrations)",
            ));
        }
        // The request's repository, else the space's own, else the workspace default.
        let space = self.settings.space_repo(task.workspace_id).await?;
        let (space_owner, space_repo) = space.unzip();
        let owner = req
            .repo_owner
            .or(space_owner)
            .or_else(|| config.default_owner.clone())
            .ok_or_else(|| {
                AppError::field(
                    "repo_owner",
                    "required (or set a default repository in settings)",
                )
            })?;
        let repo = req
            .repo_name
            .or(space_repo)
            .or_else(|| config.default_repo.clone())
            .ok_or_else(|| {
                AppError::field(
                    "repo_name",
                    "required (or set a default repository in settings)",
                )
            })?;
        let (owner, repo, _) = helpers::normalize_repo_ref(&owner, &repo, "x")?;
        let branch = helpers::canonical_branch_name(&task.key, &task.title, req.name.as_deref());
        if let Some(existing) = repository::list_for_task(&self.db, task.id)
            .await?
            .into_iter()
            .find(|l| {
                l.repo_owner == owner
                    && l.repo_name == repo
                    && l.ref_type == "branch"
                    && l.ref_name == branch
            })
        {
            return Ok(existing);
        }
        let token = config.token.as_deref().unwrap_or_default();
        let base = match req.base {
            Some(b) if !b.trim().is_empty() => b.trim().to_owned(),
            _ => self.default_branch(token, &owner, &repo).await?,
        };
        let sha = self.ref_sha(token, &owner, &repo, &base).await?;
        self.create_git_ref(token, &owner, &repo, &branch, &sha)
            .await?;
        let url = format!("https://github.com/{owner}/{repo}/tree/{branch}");
        let mut tx = self.db.begin().await?;
        let link = repository::insert_link(
            &mut *tx,
            Uuid::now_v7(),
            task.id,
            task.workspace_id,
            &owner,
            &repo,
            GitHubRefType::Branch,
            &branch,
            Some(&url),
            None,
            ctx.actor_id,
        )
        .await?;
        audit::repository::record(&mut *tx, &NewAuditEvent::for_workspace(ctx, AuditAction::GitHubBranchCreated, task.workspace_id).with_details(serde_json::json!({"task_id":task.id,"link_id":link.id,"repo":format!("{owner}/{repo}"),"branch":branch,"base":base}))).await?;
        tasks::repository::activity::record(&mut *tx, task.id, ctx.actor_id, &NewActivity::new(tasks::model::ActivityKind::BranchLinked, serde_json::json!({"repo":format!("{owner}/{repo}"),"ref_type":"branch","ref_name":branch,"url":url,"created":true}))).await?;
        tx.commit().await?;
        Ok(link)
    }
}
