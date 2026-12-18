//! Linking and unlinking tasks.

use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::LinkService;
use crate::{
    db,
    error::{AppError, AppResult},
    groups,
    tasks::{
        links::{
            model::{LinkKind, LinkRelation, MAX_LINKS_PER_TASK, TaskLink},
            repository::{self, PAIR_UNIQUE_INDEX},
        },
        model::{ActivityKind, NewActivity, Task},
        repository::{self as task_rows, activity},
        service::{TaskEditor, ensure_active, lock_task},
    },
    workspaces::model::Viewer,
};

impl LinkService {
    /// Links the task to another active task the editor can see, in the
    /// same workspace (`422` otherwise; archived `409`). At most 100 links
    /// per task; a second link of a kind between two tasks is `409`.
    pub async fn create(
        &self,
        editor: TaskEditor,
        task_id: Uuid,
        other_id: Uuid,
        relation: LinkRelation,
    ) -> AppResult<TaskLink> {
        let mut transaction = self.db.begin().await?;
        let task = lock_task(&mut transaction, editor.viewer, task_id).await?;
        editor.ensure_may_edit(&task)?;
        ensure_active(&task)?;
        let other = visible_task(&mut transaction, editor.viewer, other_id)
            .await?
            .filter(|other| other.id != task.id && other.workspace_id == task.workspace_id)
            .ok_or_else(|| {
                AppError::field(
                    "task_id",
                    "must be another task you can see in this workspace",
                )
            })?;
        ensure_active(&other)?;
        if repository::count_of_task(&mut *transaction, task.id).await? >= MAX_LINKS_PER_TASK {
            return Err(AppError::conflict("A task can have at most 100 links."));
        }
        let (kind, task_is_source) = relation.stored();
        let (source, target) = if task_is_source {
            (&task, &other)
        } else {
            (&other, &task)
        };
        let id = repository::insert(
            &mut *transaction,
            task.workspace_id,
            source.id,
            target.id,
            kind,
            editor.viewer.user_id,
        )
        .await
        .map_err(|error| {
            if db::is_unique_violation(&error, PAIR_UNIQUE_INDEX) {
                AppError::conflict("These tasks are already linked this way.")
            } else {
                error.into()
            }
        })?;
        record(
            &mut transaction,
            editor.viewer,
            ActivityKind::LinkAdded,
            id,
            kind,
            source.id,
            target.id,
        )
        .await?;
        let link = repository::of_task(
            &mut *transaction,
            task.id,
            editor.viewer.user_id,
            editor.viewer.sees_all,
        )
        .await?
        .into_iter()
        .find(|link| link.id == id)
        .ok_or(AppError::NotFound)?;
        transaction.commit().await?;
        Ok(link)
    }

    /// Removes a link the editor can see (both tasks) and may change
    /// (they may edit one of its tasks; `403` otherwise).
    pub async fn delete(&self, editor: TaskEditor, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let link = repository::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let source = lock_task(&mut transaction, editor.viewer, link.source_task_id).await?;
        let target = visible_task(&mut transaction, editor.viewer, link.target_task_id)
            .await?
            .ok_or(AppError::NotFound)?;
        editor
            .ensure_may_edit(&source)
            .or_else(|_| editor.ensure_may_edit(&target))?;
        repository::delete(&mut *transaction, id).await?;
        record(
            &mut transaction,
            editor.viewer,
            ActivityKind::LinkRemoved,
            id,
            link.kind,
            source.id,
            target.id,
        )
        .await?;
        transaction.commit().await?;
        Ok(())
    }
}

/// The task if it exists and its group is visible to the viewer.
async fn visible_task(
    connection: &mut PgConnection,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<Option<Task>> {
    let Some(task) = task_rows::find(&mut *connection, id).await? else {
        return Ok(None);
    };
    let visible = groups::repository::find_visible(
        connection,
        task.group_id,
        viewer.user_id,
        viewer.sees_all,
    )
    .await?
    .is_some();
    Ok(visible.then_some(task))
}

/// Records the change in both tasks' history, each from its own side.
async fn record(
    connection: &mut PgConnection,
    viewer: Viewer,
    kind: ActivityKind,
    link_id: Uuid,
    link_kind: LinkKind,
    source_id: Uuid,
    target_id: Uuid,
) -> AppResult<()> {
    for (task_id, other_id, is_source) in
        [(source_id, target_id, true), (target_id, source_id, false)]
    {
        let relation = LinkRelation::seen_from(link_kind, is_source);
        let entry = NewActivity::new(
            kind,
            json!({ "link_id": link_id, "task_id": other_id, "relation": relation }),
        )
        .for_actor(viewer);
        activity::record(&mut *connection, task_id, viewer.actor_id(), &entry).await?;
    }
    Ok(())
}
