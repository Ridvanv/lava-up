//! Archiving and restoring tasks (`tasks.manage`), and deleting them for good
//! (`tasks.delete`).

use serde_json::json;
use uuid::Uuid;

use super::{TaskService, lock_task};
use crate::{
    error::{AppError, AppResult},
    tasks::{
        attachments,
        model::{ActivityKind, NewActivity, Task},
        repository::{self, activity},
    },
    workspaces::model::Viewer,
};

impl TaskService {
    /// Archives the task and its active descendants (any depth). Archiving
    /// twice changes nothing.
    pub async fn archive(&self, viewer: Viewer, id: Uuid) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, viewer, id).await?;
        if current.is_archived() {
            return Ok(current);
        }
        let archived = repository::archive(&mut *transaction, id).await?;
        record(
            &mut transaction,
            viewer,
            id,
            &archived,
            ActivityKind::Archived,
        )
        .await?;
        let task = reload(&mut transaction, viewer, id).await?;
        transaction.commit().await?;

        tracing::info!(task_id = %id, actor_id = %viewer.user_id, archived = archived.len(), "task archived");
        Ok(task)
    }

    /// Restores the task and the descendants archived together with it. A
    /// subtask cannot be restored while any of its ancestors is archived
    /// (`409`).
    pub async fn restore(&self, viewer: Viewer, id: Uuid) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, viewer, id).await?;
        let Some(archived_at) = current.archived_at else {
            return Ok(current);
        };
        if repository::has_archived_ancestor(&mut *transaction, id).await? {
            return Err(AppError::conflict(
                "A parent task is archived. Restore the archived parent instead.",
            ));
        }
        let restored = repository::restore(&mut *transaction, id, archived_at).await?;
        record(
            &mut transaction,
            viewer,
            id,
            &restored,
            ActivityKind::Restored,
        )
        .await?;
        let task = reload(&mut transaction, viewer, id).await?;
        transaction.commit().await?;

        tracing::info!(task_id = %id, actor_id = %viewer.user_id, restored = restored.len(), "task restored");
        Ok(task)
    }

    /// Deletes the task permanently, with its subtasks, history and files
    /// (the stored contents are removed after the commit).
    pub async fn delete(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, viewer, id).await?;
        let files = attachments::repository::keys_of_task_tree(&mut *transaction, id).await?;
        repository::delete(&mut *transaction, id).await?;
        transaction.commit().await?;
        attachments::remove_objects(&*self.files, &files).await;

        tracing::info!(task_id = %id, key = %current.key, actor_id = %viewer.user_id, "task deleted");
        Ok(())
    }
}

/// Records `kind` for the task itself and, marked as following their parent,
/// for the subtasks that changed with it.
async fn record(
    connection: &mut sqlx::PgConnection,
    viewer: Viewer,
    id: Uuid,
    changed: &[Uuid],
    kind: ActivityKind,
) -> AppResult<()> {
    let own = NewActivity::new(kind, json!({})).for_actor(viewer);
    activity::record(&mut *connection, id, viewer.actor_id(), &own).await?;
    let subtasks: Vec<Uuid> = changed.iter().copied().filter(|task| *task != id).collect();
    if !subtasks.is_empty() {
        let with_parent = NewActivity::new(kind, json!({ "with_parent": id })).for_actor(viewer);
        activity::record_for_all(connection, &subtasks, viewer.actor_id(), &with_parent).await?;
    }
    Ok(())
}

async fn reload(connection: &mut sqlx::PgConnection, viewer: Viewer, id: Uuid) -> AppResult<Task> {
    super::load_visible(connection, viewer, id).await
}
