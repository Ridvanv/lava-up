//! Worker path: one activity wakes all enabled rules of its group.

use std::time::Duration;

use time::OffsetDateTime;
use uuid::Uuid;

use crate::{groups, users::model::Role, workspaces, workspaces::model::Viewer};

use super::super::{
    model::{NewRun, RunOutcome},
    repository::{activity, runs, worker as rows},
};
use super::{AutomationService, conditions, matcher};

/// An automated change at depth 3 may exist, but it may not start another rule.
const MAX_CHAIN_DEPTH: i32 = 3;
/// Upper bound on attempts a single task may cause inside one minute.
const MAX_RUNS_PER_MINUTE: i64 = 20;
const WINDOW: Duration = Duration::from_secs(60);

impl AutomationService {
    /// Handles one `automation_activity` job. Activity rows and rules are
    /// committed data, so a retry can safely re-check both.
    pub(super) async fn run_activity(&self, activity_id: Uuid) -> anyhow::Result<()> {
        let Some(source) = activity::source(&self.db, activity_id).await? else {
            return Ok(());
        };
        let group = groups::repository::find_visible(&self.db, source.group_id, Uuid::nil(), true)
            .await?
            .ok_or_else(|| anyhow::anyhow!("activity group no longer exists"))?;
        let workspace =
            workspaces::repository::find_visible(&self.db, group.workspace_id, Uuid::nil(), true)
                .await?
                .ok_or_else(|| anyhow::anyhow!("activity workspace no longer exists"))?;
        let blocked = group.is_archived() || workspace.is_archived();
        let rules = rows::enabled_of_group(&self.db, source.group_id).await?;
        for rule in rules {
            let key = format!("activity:{activity_id}");
            // A rule only sees activity that happened after it was saved. The
            // checkpoint is only a high-water mark: jobs are claimed in batches,
            // so it cannot safely gate out-of-order deliveries. Run keys dedupe
            // retries instead.
            if source.occurred_at < rule.created_at {
                continue;
            }
            if activity::has_run(&self.db, &rule, &key).await? {
                continue;
            }
            let (trigger, conditions_config, actions) = rule.config();
            let task = self.deps.tasks.get(read_viewer(), source.task_id).await?;
            let blocked = blocked || task.is_archived();
            if !matcher::matches(&self.db, &trigger, &source, &task).await {
                advance(&self.db, &rule, &source).await?;
                continue;
            }
            let (outcome, error) = self
                .attempt(&rule, &source, &task, &conditions_config, &actions, blocked)
                .await?;
            let error = error.map(|error| truncate(&error));
            let chain_depth = if source.chain_depth >= MAX_CHAIN_DEPTH {
                source.chain_depth
            } else {
                source.chain_depth + 1
            };
            let attempt = NewRun {
                automation_id: rule.id,
                task_id: source.task_id,
                source_activity_id: Some(source.id),
                idempotency_key: format!("activity:{activity_id}"),
                chain_depth,
                outcome,
                error,
            };
            runs::insert(&self.db, &attempt).await?;
            advance(&self.db, &rule, &source).await?;
        }
        Ok(())
    }

    async fn attempt(
        &self,
        rule: &crate::automations::model::Automation,
        source: &activity::ActivitySource,
        task: &crate::tasks::model::Task,
        conditions: &[super::super::config::Condition],
        actions: &[super::super::config::Action],
        blocked: bool,
    ) -> anyhow::Result<(RunOutcome, Option<String>)> {
        if source.chain_depth >= MAX_CHAIN_DEPTH {
            return Ok((
                RunOutcome::Skipped,
                Some("automation chain stopped at depth 3".to_owned()),
            ));
        }
        if blocked {
            return Ok((
                RunOutcome::Failed,
                Some("the task's group or workspace is archived".to_owned()),
            ));
        }
        if !conditions::check(conditions, task)
            .into_iter()
            .all(|(_, passed)| passed)
        {
            return Ok((
                RunOutcome::Skipped,
                Some("conditions did not match".to_owned()),
            ));
        }
        if conditions.contains(&super::super::config::Condition::OncePerTask)
            && runs::count_succeeded(&self.db, rule.id, task.id).await? > 0
        {
            return Ok((
                RunOutcome::Skipped,
                Some("already ran once on this task".to_owned()),
            ));
        }
        if self.rate_limited(rule.id, task.id).await? {
            return Ok((
                RunOutcome::Skipped,
                Some("rule automation rate limit reached".to_owned()),
            ));
        }
        match self
            .execute_actions(rule, task, actions, source.chain_depth + 1)
            .await
        {
            Ok(()) => Ok((RunOutcome::Succeeded, None)),
            Err(error) => Ok((RunOutcome::Failed, Some(format!("{error:#}")))),
        }
    }

    pub(super) async fn rate_limited(&self, rule_id: Uuid, task_id: Uuid) -> anyhow::Result<bool> {
        let since = OffsetDateTime::now_utc() - WINDOW;
        Ok(runs::count_since(&self.db, rule_id, task_id, since).await? >= MAX_RUNS_PER_MINUTE)
    }
}

fn read_viewer() -> Viewer {
    Viewer {
        user_id: Uuid::nil(),
        role: Role::Admin,
        required: None,
        sees_all: true,
        automation_id: None,
        chain_depth: 0,
    }
}

async fn advance(
    db: &sqlx::PgPool,
    rule: &crate::automations::model::Automation,
    source: &activity::ActivitySource,
) -> anyhow::Result<()> {
    rows::advance_checkpoint(db, rule.id, source.id).await?;
    Ok(())
}

fn truncate(message: &str) -> String {
    message.chars().take(500).collect()
}
