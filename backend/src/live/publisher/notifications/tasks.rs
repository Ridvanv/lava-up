//! Task, comment and checklist notifications.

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
    /// The assignee gets a stored notification; task participants get a hint.
    pub async fn task_assigned(
        &self,
        task_id: Uuid,
        user_id: Uuid,
        actor_id: Uuid,
    ) -> AppResult<()> {
        let task = tasks::repository::find_with_visibility(&self.db, task_id, true)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        self.notify(NewNotification::task(
            user_id,
            task.workspace_id,
            task_id,
            NotificationKind::TaskAssigned,
            actor_id,
            format!("{}: you were assigned", task.title),
        ))
        .await?;
        self.task_changed(task_id, ChangeKind::Assigned).await
    }

    /// Watchers get a hint and a stored notification about the status change.
    pub async fn task_status_changed(&self, task_id: Uuid, actor_id: Uuid) -> AppResult<()> {
        let task = tasks::repository::find_with_visibility(&self.db, task_id, true)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        for user_id in self.task_recipients(task_id).await? {
            if user_id == actor_id {
                continue;
            }
            self.notify(NewNotification::task(
                user_id,
                task.workspace_id,
                task_id,
                NotificationKind::TaskStatusChanged,
                actor_id,
                format!("{}: status changed", task.title),
            ))
            .await?;
        }
        self.task_changed(task_id, ChangeKind::StatusChanged).await
    }

    /// Everyone watching the task except the author is told about a comment.
    pub async fn comment_created(&self, task_id: Uuid, actor_id: Uuid) -> AppResult<()> {
        let task = tasks::repository::find_with_visibility(&self.db, task_id, true)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        for user_id in repository::task_recipients(&self.db, task_id).await? {
            if user_id == actor_id {
                continue;
            }
            self.notify(NewNotification::task(
                user_id,
                task.workspace_id,
                task_id,
                NotificationKind::CommentCreated,
                actor_id,
                format!("{}: new comment", task.title),
            ))
            .await?;
        }
        self.task_changed(task_id, ChangeKind::Updated).await
    }

    /// A stored mention for users who would not already get a comment
    /// notification; watchers are covered by `comment_created`.
    pub async fn mention_created(
        &self,
        task_id: Uuid,
        mentioned: Vec<Uuid>,
        actor_id: Uuid,
    ) -> AppResult<()> {
        if mentioned.is_empty() {
            return Ok(());
        }
        let task = tasks::repository::find_with_visibility(&self.db, task_id, true)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        let already_told = repository::task_recipients(&self.db, task_id).await?;
        for user_id in mentioned {
            if user_id == actor_id || already_told.contains(&user_id) {
                continue;
            }
            self.notify(NewNotification::task(
                user_id,
                task.workspace_id,
                task_id,
                NotificationKind::MentionCreated,
                actor_id,
                format!("{}: you were mentioned", task.title),
            ))
            .await?;
        }
        Ok(())
    }

    /// The assignee of a checklist item is told when someone assigns it to them.
    pub async fn checklist_item_assigned(
        &self,
        task_id: Uuid,
        item_id: Uuid,
        user_id: Uuid,
        actor_id: Uuid,
        text: &str,
    ) -> AppResult<()> {
        let task = tasks::repository::find_with_visibility(&self.db, task_id, true)
            .await?
            .ok_or(crate::error::AppError::NotFound)?;
        self.notify(NewNotification {
            user_id,
            workspace_id: task.workspace_id,
            kind: NotificationKind::ChecklistItemAssigned,
            resource_type: "checklist_item",
            resource_id: item_id,
            actor_id: Some(actor_id),
            title: "Checklist item assigned".into(),
            body: Some(text.to_owned()),
        })
        .await
        .map(|_| ())
    }
}

impl NotificationService {
    /// Mention on a page: notify mentioned user once (no duplicate for same save).
    pub async fn page_mention_created(
        &self,
        workspace_id: Uuid,
        page_id: Uuid,
        mentioned: Vec<Uuid>,
        actor_id: Uuid,
        page_title: &str,
    ) -> AppResult<()> {
        for user_id in mentioned {
            if user_id == actor_id {
                continue;
            }
            self.notify(NewNotification {
                user_id,
                workspace_id,
                kind: NotificationKind::MentionCreated,
                resource_type: "page",
                resource_id: page_id,
                actor_id: Some(actor_id),
                title: format!("{page_title}: you were mentioned"),
                body: None,
            })
            .await?;
        }
        Ok(())
    }
}
