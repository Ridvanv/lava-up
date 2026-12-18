//! Read-side rule helpers kept separate from the write methods.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{
    access::model::Feature,
    error::{AppError, AppResult},
    groups::{self, model::LockedGroup},
    pagination::{PageRequest, Paginated},
    validation::single_line_text,
    workspaces::model::Viewer,
};

use super::super::{
    dto::{ConditionResult, DryRunRequest, DryRunResponse, RunPage},
    model::Automation,
    repository::{automations as rows, runs},
};
use super::{AutomationService, conditions};

/// Loads a rule or returns `404`.
pub(super) async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> AppResult<Automation> {
    rows::find(executor, id).await?.ok_or(AppError::NotFound)
}

/// Locks and validates a rule's group for a write.
pub(super) async fn lock_group(
    service: &AutomationService,
    connection: &mut PgConnection,
    viewer: Viewer,
    group_id: Uuid,
) -> AppResult<LockedGroup> {
    let locked = groups::repository::lock_visible(
        &mut *connection,
        group_id,
        viewer.user_id,
        viewer.sees_all,
    )
    .await?
    .ok_or(AppError::NotFound)?;
    service
        .access
        .require_feature(locked.group.workspace_id, Feature::Automations)
        .await?;
    locked.ensure_changeable()?;
    Ok(locked)
}

pub(super) fn name(raw: &str) -> AppResult<String> {
    single_line_text(raw, 100).map_err(|message| AppError::field("name", message))
}

impl AutomationService {
    /// Runs of one rule, newest first, with a cursor.
    pub async fn runs_of_automation(
        &self,
        viewer: Viewer,
        id: Uuid,
        page: PageRequest,
    ) -> AppResult<RunPage> {
        let rule = find(&self.db, id).await?;
        let group = self.deps.groups.get(viewer, rule.group_id).await?;
        self.access
            .require_feature(group.workspace_id, Feature::Automations)
            .await?;
        let found = runs::of_automation(&self.db, id, page).await?;
        Ok(Paginated::from_rows(found, page, |run| run.id))
    }

    /// Runs of one task. The group visibility check is done by `TaskService`.
    pub async fn runs_of_task(
        &self,
        viewer: Viewer,
        task_id: Uuid,
        page: PageRequest,
    ) -> AppResult<RunPage> {
        let task = self.deps.tasks.get(viewer, task_id).await?;
        self.access
            .require_feature(task.workspace_id, Feature::Automations)
            .await?;
        let found = runs::of_task(&self.db, task_id, page).await?;
        Ok(Paginated::from_rows(found, page, |run| run.id))
    }

    /// Reports which conditions hold for a task. Nothing is written.
    pub async fn dry_run(
        &self,
        viewer: Viewer,
        id: Uuid,
        body: DryRunRequest,
    ) -> AppResult<DryRunResponse> {
        let rule = find(&self.db, id).await?;
        let group = self.deps.groups.get(viewer, rule.group_id).await?;
        self.access
            .require_feature(group.workspace_id, Feature::Automations)
            .await?;
        let task = self.deps.tasks.get(viewer, body.task_id).await?;
        if task.group_id != rule.group_id {
            return Err(AppError::field(
                "task_id",
                "must be a task of the rule's group",
            ));
        }
        let (_, conditions, actions) = rule.config();
        let checked = conditions::check(&conditions, &task);
        let would_run = rule.enabled
            && !group.is_archived()
            && !task.is_archived()
            && !self.rate_limited(rule.id, task.id).await?
            && checked.iter().all(|(_, passed)| *passed);
        Ok(DryRunResponse {
            would_run,
            conditions: checked
                .into_iter()
                .map(|(condition, passed)| ConditionResult { condition, passed })
                .collect(),
            actions,
        })
    }
}
