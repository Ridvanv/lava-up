//! Comment use cases.
//!
//! Comments belong to a task, so the task decides access: whoever can see
//! the task reads and writes its comments (`work.view`). Authors edit their
//! own comments; authors and holders of `comments.moderate` (Admin) delete
//! them. Writing takes the task's group lock like every task change, and
//! archived tasks, groups and workspaces are read-only (`409`). A commenter
//! starts watching the task; mentions are kept for users who can see it.

use std::sync::Arc;

use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    model::{Comment, Commenter},
    repository,
    values::CommentBody,
};
use crate::{
    error::{AppError, AppResult},
    infra::storage::FileStore,
    pagination::PageRequest,
    tasks::{
        TaskService, attachments,
        model::{ActivityKind, NewActivity, Task},
        repository::{activity, watchers},
        service::{ensure_active, lock_task},
    },
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct CommentService {
    db: sqlx::PgPool,
    tasks: TaskService,
    /// Attachment contents, removed when a comment with files is deleted.
    files: Arc<dyn FileStore>,
}

impl CommentService {
    pub fn new(db: sqlx::PgPool, tasks: TaskService, files: Arc<dyn FileStore>) -> Self {
        Self { db, tasks, files }
    }

    /// A page of the task's comments, oldest first. `404` if not visible.
    pub async fn list(
        &self,
        viewer: Viewer,
        task_id: Uuid,
        page: PageRequest,
    ) -> AppResult<Vec<Comment>> {
        self.tasks.get(viewer, task_id).await?;
        Ok(repository::list(&self.db, task_id, page).await?)
    }

    pub async fn create(
        &self,
        viewer: Viewer,
        task_id: Uuid,
        body: &CommentBody,
    ) -> AppResult<Comment> {
        let mut transaction = self.db.begin().await?;
        let task = lock_active_task(&mut transaction, viewer, task_id).await?;
        let id = repository::insert(&mut *transaction, task.id, viewer.actor_id(), body.as_str())
            .await?;
        repository::set_mentions(
            &mut transaction,
            id,
            task.group_id,
            &body.mentioned_user_ids(),
        )
        .await?;
        record(
            &mut transaction,
            viewer,
            task.id,
            ActivityKind::CommentAdded,
            id,
        )
        .await?;
        watchers::add_if_member(&mut *transaction, task.id, task.group_id, viewer.user_id).await?;
        let comment = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(comment)
    }

    /// Only the author edits a comment (`403`). The same text changes nothing.
    pub async fn update(&self, viewer: Viewer, id: Uuid, body: &CommentBody) -> AppResult<Comment> {
        let mut transaction = self.db.begin().await?;
        let (comment, task) = lock_comment(&mut transaction, viewer, id).await?;
        if comment.author_id != Some(viewer.user_id) {
            return Err(AppError::Forbidden);
        }
        if comment.body == body.as_str() {
            return Ok(comment);
        }
        repository::update_body(&mut *transaction, id, body.as_str()).await?;
        repository::set_mentions(
            &mut transaction,
            id,
            task.group_id,
            &body.mentioned_user_ids(),
        )
        .await?;
        record(
            &mut transaction,
            viewer,
            task.id,
            ActivityKind::CommentEdited,
            id,
        )
        .await?;
        let comment = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(comment)
    }

    /// The author or a moderator deletes a comment for good (`403` otherwise).
    pub async fn delete(&self, commenter: Commenter, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let (comment, task) = lock_comment(&mut transaction, commenter.viewer, id).await?;
        if comment.author_id != Some(commenter.viewer.user_id) && !commenter.moderates {
            return Err(AppError::Forbidden);
        }
        let files = attachments::repository::keys_of_comment(&mut *transaction, id).await?;
        repository::delete(&mut *transaction, id).await?;
        record(
            &mut transaction,
            commenter.viewer,
            task.id,
            ActivityKind::CommentDeleted,
            id,
        )
        .await?;
        transaction.commit().await?;
        attachments::remove_objects(&*self.files, &files).await;

        tracing::info!(comment_id = %id, task_id = %task.id, actor_id = %commenter.viewer.user_id, "comment deleted");
        Ok(())
    }
}

/// Locks the task's group and checks that the task may take changes.
async fn lock_active_task(
    connection: &mut PgConnection,
    viewer: Viewer,
    task_id: Uuid,
) -> AppResult<Task> {
    let task = lock_task(connection, viewer, task_id).await?;
    ensure_active(&task)?;
    Ok(task)
}

/// The comment and its task, under the task's group lock. `404` if the
/// comment does not exist or its task is not visible.
async fn lock_comment(
    connection: &mut PgConnection,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<(Comment, Task)> {
    let task_id = repository::find(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?
        .task_id;
    let task = lock_active_task(connection, viewer, task_id).await?;
    let comment = reload(connection, id).await?;
    Ok((comment, task))
}

async fn reload(connection: &mut PgConnection, id: Uuid) -> AppResult<Comment> {
    repository::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}

async fn record(
    connection: &mut PgConnection,
    viewer: Viewer,
    task_id: Uuid,
    kind: ActivityKind,
    comment_id: Uuid,
) -> AppResult<()> {
    let entry = NewActivity::new(kind, json!({ "comment_id": comment_id })).for_actor(viewer);
    activity::record(connection, task_id, viewer.actor_id(), &entry).await?;
    Ok(())
}
