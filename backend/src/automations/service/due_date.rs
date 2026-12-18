//! Daily, workspace-local due-date scans.

use time::{Date, Duration};
use uuid::Uuid;

use crate::{
    automations::{config::Trigger, repository::activity},
    jobs::{self, AutomationDueDateJob},
    tasks::{recurrence::repository::schedule, values::parse_date},
};

use super::AutomationService;

impl AutomationService {
    /// Creates one `due_date_reached` activity per task, day and offset. The
    /// activity's enqueue trigger then runs the matching rules.
    pub(super) async fn scan_due_date(
        &self,
        workspace_id: Uuid,
        raw_day: &str,
    ) -> anyhow::Result<()> {
        let day = parse_date(raw_day).map_err(anyhow::Error::msg)?;
        let rules =
            super::super::repository::worker::enabled_of_workspace(&self.db, workspace_id).await?;
        let mut offsets = Vec::new();
        for rule in rules {
            if let Trigger::DueDateReached { offset_days } = rule.config().0
                && !offsets.contains(&offset_days)
            {
                offsets.push(offset_days);
            }
        }
        for offset in offsets {
            // A negative offset means "that many days before the due date",
            // so the due date itself is this many days after the scan day.
            let Some(target) = day.checked_add(Duration::days(i64::from(-offset))) else {
                continue;
            };
            for task_id in activity::due_on(&self.db, workspace_id, target).await? {
                activity::record_due_date(&self.db, task_id, day, offset).await?;
            }
        }
        Ok(())
    }

    /// Queues today's scan once per workspace, at the workspace's local day.
    /// Repeating this call is harmless: the job's unique key is workspace/day.
    pub async fn seed_due_date_jobs(&self) -> anyhow::Result<()> {
        for workspace_id in activity::active_workspaces(&self.db).await? {
            let Some(zone) = schedule::workspace_zone(&self.db, workspace_id).await? else {
                continue;
            };
            let day = schedule::local_today(&self.db, &zone).await?;
            enqueue(&self.db, workspace_id, day).await?;
        }
        Ok(())
    }
}

/// Exposed for the worker handler and tests that need a specific local day.
pub(super) async fn enqueue(
    db: &sqlx::PgPool,
    workspace_id: Uuid,
    day: Date,
) -> anyhow::Result<()> {
    let day = day.to_string();
    let job = AutomationDueDateJob {
        workspace_id,
        day: day.clone(),
    };
    let run_at = None;
    jobs::enqueue(
        db,
        &jobs::Job::AutomationDueDate(job),
        &format!("automation-due-date:{workspace_id}:{day}"),
        run_at,
    )
    .await?;
    Ok(())
}
