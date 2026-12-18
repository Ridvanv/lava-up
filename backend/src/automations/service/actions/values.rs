//! Value construction shared by task-changing actions.

use sqlx::PgPool;
use time::{Date, Duration};

use crate::{
    automations::config::DueDateBase,
    error::{AppError, AppResult},
    tasks::{model::Task, recurrence::repository::schedule, service::UpdateTask},
};

/// Builds an update that changes only the field the action names.
pub(super) fn update(change: impl FnOnce(&mut UpdateTask)) -> UpdateTask {
    let mut command = UpdateTask {
        title: None,
        description: None,
        kind: None,
        status_id: None,
        priority: None,
        story_points: None,
        start_date: None,
        due_date: None,
        parent_task_id: None,
        work_note: None,
    };
    change(&mut command);
    command
}

/// Resolves a relative due date in the workspace's local calendar.
pub(super) async fn relative_due_date(
    db: &PgPool,
    task: &Task,
    days: i32,
    base: DueDateBase,
) -> AppResult<Date> {
    let base_day = match base {
        DueDateBase::Today => {
            let zone = schedule::workspace_zone(db, task.workspace_id)
                .await?
                .ok_or(AppError::NotFound)?;
            schedule::local_today(db, &zone).await?
        }
        DueDateBase::StartDate => task
            .start_date
            .ok_or_else(|| AppError::field("actions", "the task has no start date"))?,
    };
    base_day
        .checked_add(Duration::days(i64::from(days)))
        .ok_or_else(|| AppError::field("actions", "relative due date is out of range"))
}
