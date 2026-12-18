//! Changing and removing rows of `tasks`. No business rules here.

use sqlx::PgExecutor;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use crate::tasks::model::{TaskKind, TaskPriority};

/// Field changes; `None` leaves a field unchanged, `Some(None)` clears it.
pub struct FieldChanges<'a> {
    pub title: Option<&'a str>,
    pub description: Option<Option<&'a str>>,
    pub status_id: Option<Uuid>,
    pub kind: Option<TaskKind>,
    pub priority: Option<Option<TaskPriority>>,
    pub story_points: Option<Option<i32>>,
    pub start_date: Option<Option<Date>>,
    pub due_date: Option<Option<Date>>,
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    changes: &FieldChanges<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/changes/update.sql",
        id,
        changes.title,
        changes.description.is_some(),
        changes.description.flatten(),
        changes.status_id,
        changes.kind as Option<TaskKind>,
        changes.priority.is_some(),
        changes.priority.flatten() as Option<TaskPriority>,
        changes.start_date.is_some(),
        changes.start_date.flatten(),
        changes.due_date.is_some(),
        changes.due_date.flatten(),
        changes.story_points.is_some(),
        changes.story_points.flatten(),
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Moves the task under another parent (or to the top level).
pub async fn set_parent(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    parent_task_id: Option<Uuid>,
    position: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/changes/set_parent.sql",
        id,
        parent_task_id,
        position,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Archives the task and its active descendants (any depth) with one
/// timestamp. Returns the ids archived.
pub async fn archive(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/changes/archive.sql", id,)
        .fetch_all(executor)
        .await
}

/// Restores the task and the descendants archived together with it (same
/// timestamp). A descendant archived on its own earlier stays archived, and
/// so does everything that was archived with it. Returns the ids restored.
pub async fn restore(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    archived_at: OffsetDateTime,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/changes/restore.sql", id, archived_at,)
        .fetch_all(executor)
        .await
}

/// Deletes the task; its whole subtree, assignees, tags, checklists and
/// activity go with it.
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/changes/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Whether `candidate` is `root` or one of its descendants.
pub async fn is_in_subtree(
    executor: impl PgExecutor<'_>,
    root: Uuid,
    candidate: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/changes/is_in_subtree.sql", root, candidate,)
        .fetch_one(executor)
        .await
}

/// Whether any ancestor of the task is archived.
pub async fn has_archived_ancestor(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/changes/has_archived_ancestor.sql", id,)
        .fetch_one(executor)
        .await
}
