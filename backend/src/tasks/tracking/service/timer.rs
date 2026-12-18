//! Timers: starting one stops the caller's running timer; stopping ends one.

use std::time::Duration;

use time::OffsetDateTime;
use uuid::Uuid;

use super::{TimeService, ensure_may_change, lock_active_task, reload};
use crate::{
    error::{AppError, AppResult},
    jobs::{self, Job, TimerReminderJob},
    tasks::{
        model::Task,
        service::{TaskEditor, lock_task},
        tracking::{model::TimeEntry, repository},
    },
    workspaces::model::Viewer,
};

/// A running timer this long gets one reminder. The job is idempotent and is
/// harmless if the timer was stopped before it fired.
const TIMER_REMINDER_AFTER: Duration = Duration::from_secs(30 * 60);

impl TimeService {
    /// Starts a timer on the task. The caller's running timer, on any task,
    /// stops first. `404` if the task is not visible; `409` if it or its
    /// group or workspace is archived.
    pub async fn start_timer(
        &self,
        viewer: Viewer,
        task_id: Uuid,
        note: Option<&str>,
    ) -> AppResult<TimeEntry> {
        let mut transaction = self.db.begin().await?;
        let task: Task = lock_active_task(&mut transaction, viewer, task_id).await?;
        repository::entries::lock_user(&mut transaction, viewer.user_id).await?;
        repository::entries::stop_running(&mut *transaction, viewer.user_id).await?;
        let id = repository::entries::insert_running(
            &mut *transaction,
            task.id,
            task.group_id,
            viewer.user_id,
            note,
        )
        .await?;
        jobs::enqueue(
            &mut *transaction,
            &Job::TimerReminder(TimerReminderJob { entry_id: id }),
            &format!("timer-reminder:{id}"),
            Some(OffsetDateTime::now_utc() + TIMER_REMINDER_AFTER),
        )
        .await?;
        let entry = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(entry)
    }

    /// Stops a running timer. The owner stops their own; managers stop any.
    /// Works on archived tasks, so a timer can always end. `409` if it is
    /// already stopped.
    pub async fn stop_timer(&self, editor: TaskEditor, id: Uuid) -> AppResult<TimeEntry> {
        let mut transaction = self.db.begin().await?;
        let task_id = repository::entries::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?
            .task_id;
        lock_task(&mut transaction, editor.viewer, task_id).await?;
        let entry = reload(&mut transaction, id).await?;
        ensure_may_change(editor, &entry)?;
        if entry.ended_at.is_some() {
            return Err(AppError::conflict("The timer is already stopped."));
        }
        repository::entries::stop(&mut *transaction, id).await?;
        let entry = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(entry)
    }
}
