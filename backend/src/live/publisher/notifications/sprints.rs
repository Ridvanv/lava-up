//! Sprint lifecycle notifications.

use uuid::Uuid;

use crate::{
    error::AppResult,
    live::{
        model::{NewNotification, NotificationKind},
        repository,
        service::NotificationService,
    },
};

impl NotificationService {
    /// All active group members hear that a sprint started or completed.
    pub async fn sprint_changed(
        &self,
        sprint_id: Uuid,
        group_id: Uuid,
        actor_id: Uuid,
        completed: bool,
    ) -> AppResult<()> {
        let workspace_id = crate::groups::repository::find(&self.db, group_id)
            .await?
            .workspace_id;
        let (kind, title) = if completed {
            (NotificationKind::SprintCompleted, "Sprint completed")
        } else {
            (NotificationKind::SprintStarted, "Sprint started")
        };
        for user_id in repository::group_recipients(&self.db, group_id).await? {
            if user_id == actor_id {
                continue;
            }
            self.notify(NewNotification {
                user_id,
                workspace_id,
                kind,
                resource_type: "sprint",
                resource_id: sprint_id,
                actor_id: Some(actor_id),
                title: title.into(),
                body: None,
            })
            .await?;
        }
        self.publish_sprint(sprint_id, group_id, workspace_id, completed)
            .await
    }

    /// Group members' open pages reload the sprint (no notification): its
    /// details changed, such as who its story points are hidden from.
    pub async fn sprint_updated(&self, sprint_id: Uuid, group_id: Uuid) -> AppResult<()> {
        let workspace_id = crate::groups::repository::find(&self.db, group_id)
            .await?
            .workspace_id;
        self.publish_sprint(sprint_id, group_id, workspace_id, true)
            .await
    }
}
