//! Notifications caused by an automation rule.

use uuid::Uuid;

use crate::{
    error::AppResult,
    lavaup::live::v1::ChangeKind,
    live::{
        model::{NewNotification, NotificationKind},
        repository,
        service::NotificationService,
    },
    tasks::model::Task,
};

impl NotificationService {
    /// Stores one system-actor notification per eligible recipient and fans
    /// out the existing typed notification event. No human actor is invented.
    pub async fn automation_notified(
        &self,
        rule_id: Uuid,
        task: &Task,
        users: &[Uuid],
        watchers: bool,
    ) -> AppResult<()> {
        let recipients =
            repository::automation_recipients(&self.db, task.id, task.group_id, users, watchers)
                .await?;
        for user_id in recipients {
            self.notify(NewNotification::system_task(
                user_id,
                task.workspace_id,
                task.id,
                NotificationKind::AutomationTriggered,
                format!("Automation {} notified you about {}", rule_id, task.title),
            ))
            .await?;
        }
        Ok(())
    }

    /// An automation posted a comment: the people it tags get a system-actor
    /// mention, and everyone on the task gets a hint so open pages show it.
    pub async fn automation_commented(&self, task: &Task, mentioned: &[Uuid]) -> AppResult<()> {
        for user_id in mentioned {
            self.notify(NewNotification::system_task(
                *user_id,
                task.workspace_id,
                task.id,
                NotificationKind::MentionCreated,
                format!("{}: an automation mentioned you", task.title),
            ))
            .await?;
        }
        self.task_changed(task.id, ChangeKind::Updated).await
    }
}
