//! Typed live hints fanned out to the users already allowed to see a change.

use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    error::AppResult,
    lavaup::live::v1::{
        __buffa::oneof::event_envelope::Payload, ChangeKind, SprintChangedEvent, TaskChangedEvent,
    },
    live::{model::LiveEvent, repository, service::NotificationService},
    tasks,
};

impl NotificationService {
    pub(super) async fn task_recipients(&self, task_id: Uuid) -> AppResult<Vec<Uuid>> {
        Ok(repository::task_recipients(&self.db, task_id).await?)
    }

    pub(super) async fn task_changed(&self, task_id: Uuid, change: ChangeKind) -> AppResult<()> {
        let task = tasks::repository::find_with_visibility(&self.db, task_id, true)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        self.hub
            .publish(LiveEvent {
                id: Uuid::now_v7(),
                occurred_at: OffsetDateTime::now_utc(),
                recipients: self.task_recipients(task_id).await?,
                cursor: None,
                payload: Payload::TaskChanged(Box::new(TaskChangedEvent {
                    task_id: task_id.to_string(),
                    workspace_id: task.workspace_id.to_string(),
                    group_id: task.group_id.to_string(),
                    change: change.into(),
                    ..Default::default()
                })),
            })
            .await;
        Ok(())
    }

    pub(super) async fn publish_sprint(
        &self,
        sprint_id: Uuid,
        group_id: Uuid,
        workspace_id: Uuid,
        completed: bool,
    ) -> AppResult<()> {
        self.hub
            .publish(LiveEvent {
                id: Uuid::now_v7(),
                occurred_at: OffsetDateTime::now_utc(),
                recipients: repository::group_recipients(&self.db, group_id).await?,
                cursor: None,
                payload: Payload::SprintChanged(Box::new(SprintChangedEvent {
                    sprint_id: sprint_id.to_string(),
                    workspace_id: workspace_id.to_string(),
                    group_id: group_id.to_string(),
                    change: if completed {
                        ChangeKind::Updated
                    } else {
                        ChangeKind::StatusChanged
                    }
                    .into(),
                    ..Default::default()
                })),
            })
            .await;
        Ok(())
    }
}
