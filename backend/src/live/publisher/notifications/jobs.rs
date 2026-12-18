//! Notifications produced by committed background jobs.

use uuid::Uuid;

use crate::{
    error::AppResult,
    lavaup::live::v1::ChangeKind,
    live::{
        model::{NewNotification, NotificationKind},
        repository,
        service::NotificationService,
    },
    tasks,
};

impl NotificationService {
    /// Assignees of a newly created recurring occurrence are notified by the
    /// background job, with no human actor.
    pub async fn recurring_occurrence(&self, task_id: Uuid) -> AppResult<()> {
        let task = tasks::repository::find_with_visibility(&self.db, task_id, true)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        for user_id in repository::task_recipients(&self.db, task_id).await? {
            self.notify(NewNotification::system_task(
                user_id,
                task.workspace_id,
                task_id,
                NotificationKind::RecurringOccurrenceCreated,
                format!("{}: new recurring occurrence", task.title),
            ))
            .await?;
        }
        self.task_changed(task_id, ChangeKind::Created).await
    }

    /// A timer that is still running when its reminder job fires.
    pub async fn timer_reminder(&self, entry_id: Uuid) -> AppResult<()> {
        let Some(entry) = tasks::tracking::repository::entries::find(&self.db, entry_id).await?
        else {
            return Ok(());
        };
        if entry.ended_at.is_some() {
            return Ok(());
        }
        let task = tasks::repository::find_with_visibility(&self.db, entry.task_id, true)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        self.notify(NewNotification::system_task(
            entry.user_id,
            task.workspace_id,
            task.id,
            NotificationKind::TimerReminder,
            format!("{}: your timer is still running", task.title),
        ))
        .await
        .map(|_| ())
    }
}
