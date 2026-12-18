//! A task's time summary and its estimate.

use uuid::Uuid;

use super::{TimeService, lock_active_task};
use crate::{
    error::{AppError, AppResult},
    tasks::{
        service::TaskEditor,
        tracking::{
            model::{Period, TaskTimeSummary},
            repository::{estimates, totals},
        },
    },
    workspaces::model::Viewer,
};

impl TimeService {
    /// The task's estimate and what was logged on it and its subtasks, per
    /// user, day and week. `404` if the task is not visible.
    pub async fn summary(&self, viewer: Viewer, task_id: Uuid) -> AppResult<TaskTimeSummary> {
        self.tasks.get(viewer, task_id).await?;
        let (estimate_minutes, total_estimate_minutes) =
            estimates::of_task_and_subtasks(&self.db, task_id).await?;
        let time_zone = totals::time_zone_of_task(&self.db, task_id)
            .await?
            .ok_or(AppError::NotFound)?;
        let users = totals::spent_by_user(&self.db, task_id).await?;
        let days = totals::spent_by_period(&self.db, task_id, &time_zone, Period::Day).await?;
        let weeks = totals::spent_by_period(&self.db, task_id, &time_zone, Period::Week).await?;
        Ok(TaskTimeSummary {
            estimate_minutes,
            total_estimate_minutes,
            spent_seconds: users.iter().map(|user| user.seconds).sum(),
            users,
            days,
            weeks,
        })
    }

    /// Sets or clears the task's estimate. Whoever may edit the task (`403`
    /// otherwise); `409` if the task is archived.
    pub async fn set_estimate(
        &self,
        editor: TaskEditor,
        task_id: Uuid,
        minutes: Option<i32>,
    ) -> AppResult<Option<i32>> {
        let mut transaction = self.db.begin().await?;
        let task = lock_active_task(&mut transaction, editor.viewer, task_id).await?;
        editor.ensure_may_edit(&task)?;
        estimates::set(&mut *transaction, task_id, minutes).await?;
        transaction.commit().await?;
        Ok(minutes)
    }

    /// Plans the task in a month, or takes it out with `None`. Whoever may edit the task
    /// (`403` otherwise); `409` if the task is archived.
    pub async fn set_planned_month(
        &self,
        editor: TaskEditor,
        task_id: Uuid,
        month: Option<time::Date>,
    ) -> AppResult<Option<time::Date>> {
        let mut transaction = self.db.begin().await?;
        let task = lock_active_task(&mut transaction, editor.viewer, task_id).await?;
        editor.ensure_may_edit(&task)?;
        estimates::set_planned_month(&mut *transaction, task_id, month).await?;
        transaction.commit().await?;
        Ok(month)
    }
}
