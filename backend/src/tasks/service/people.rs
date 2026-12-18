//! Assignees (`tasks.manage`) and tags (whoever may edit the task).

use serde_json::json;
use uuid::Uuid;

use super::{TaskEditor, TaskService, ensure_active, lock_task};
use crate::{
    db,
    error::{AppError, AppResult},
    tasks::{
        model::{ActivityKind, NewActivity, Task},
        repository::{
            activity,
            people::{self, ASSIGNEE_GROUP_MEMBER_FOREIGN_KEY, TAG_SAME_WORKSPACE_FOREIGN_KEY},
            watchers,
        },
    },
    users::{self, model::UserStatus},
    workspaces::{
        model::Viewer,
        tags::{model::MAX_TAGS_PER_ITEM, service::tag_of_workspace},
    },
};

const NOT_A_GROUP_MEMBER: &str = "Only members of the task's group can be assigned.";

impl TaskService {
    /// Assigns a member of the task's group. Assigning twice changes nothing.
    pub async fn add_assignee(&self, viewer: Viewer, id: Uuid, user_id: Uuid) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, viewer, id).await?;
        ensure_active(&current)?;
        let user = users::repository::find_by_id(&mut *transaction, user_id)
            .await?
            .ok_or(AppError::NotFound)?;
        if user.status == UserStatus::Deactivated {
            return Err(AppError::conflict("Deactivated users cannot be assigned."));
        }
        let added = people::add_assignee(
            &mut *transaction,
            id,
            current.group_id,
            user_id,
            viewer.actor_id(),
        )
        .await
        .map_err(|error| {
            if db::is_foreign_key_violation(&error, ASSIGNEE_GROUP_MEMBER_FOREIGN_KEY) {
                AppError::conflict(NOT_A_GROUP_MEMBER)
            } else {
                error.into()
            }
        })?;
        if !added {
            return Ok(current);
        }
        let entry = NewActivity::new(ActivityKind::AssigneeAdded, json!({ "user_id": user_id }))
            .for_actor(viewer);
        activity::record(&mut *transaction, id, viewer.actor_id(), &entry).await?;
        watchers::add_if_member(&mut *transaction, id, current.group_id, user_id).await?;
        finish(transaction, viewer, id).await
    }

    /// `404` if the user was not assigned.
    pub async fn remove_assignee(
        &self,
        viewer: Viewer,
        id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, viewer, id).await?;
        ensure_active(&current)?;
        if !people::remove_assignee(&mut *transaction, id, user_id).await? {
            return Err(AppError::NotFound);
        }
        let entry = NewActivity::new(ActivityKind::AssigneeRemoved, json!({ "user_id": user_id }))
            .for_actor(viewer);
        activity::record(&mut *transaction, id, viewer.actor_id(), &entry).await?;
        finish(transaction, viewer, id).await
    }

    /// Puts a tag of the task's workspace on the task. No-op if already
    /// there; `404` for a tag of another workspace; at most 20 tags (`409`).
    pub async fn add_tag(&self, editor: TaskEditor, id: Uuid, tag_id: Uuid) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, editor.viewer, id).await?;
        editor.ensure_may_edit(&current)?;
        ensure_active(&current)?;
        tag_of_workspace(&mut transaction, current.workspace_id, tag_id).await?;
        // The foreign key also covers a tag deleted in the meantime.
        let added = people::add_tag(
            &mut *transaction,
            id,
            current.workspace_id,
            tag_id,
            editor.viewer.actor_id(),
        )
        .await
        .map_err(|error| {
            if db::is_foreign_key_violation(&error, TAG_SAME_WORKSPACE_FOREIGN_KEY) {
                AppError::NotFound
            } else {
                error.into()
            }
        })?;
        if !added {
            return Ok(current);
        }
        if people::count_tags(&mut *transaction, id).await? > MAX_TAGS_PER_ITEM {
            return Err(AppError::conflict("A task can carry at most 20 tags."));
        }
        let entry = NewActivity::new(ActivityKind::TagAdded, json!({ "tag_id": tag_id }))
            .for_actor(editor.viewer);
        activity::record(&mut *transaction, id, editor.viewer.actor_id(), &entry).await?;
        finish(transaction, editor.viewer, id).await
    }

    /// Takes a tag off the task. `404` if it was not on it.
    pub async fn remove_tag(&self, editor: TaskEditor, id: Uuid, tag_id: Uuid) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let current = lock_task(&mut transaction, editor.viewer, id).await?;
        editor.ensure_may_edit(&current)?;
        ensure_active(&current)?;
        if !people::remove_tag(&mut *transaction, id, tag_id).await? {
            return Err(AppError::NotFound);
        }
        let entry = NewActivity::new(ActivityKind::TagRemoved, json!({ "tag_id": tag_id }))
            .for_actor(editor.viewer);
        activity::record(&mut *transaction, id, editor.viewer.actor_id(), &entry).await?;
        finish(transaction, editor.viewer, id).await
    }
}

/// Reads the changed task and commits.
async fn finish(
    mut transaction: sqlx::Transaction<'_, sqlx::Postgres>,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<Task> {
    let task = super::load_visible(&mut transaction, viewer, id).await?;
    transaction.commit().await?;
    Ok(task)
}
