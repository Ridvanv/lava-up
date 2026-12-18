//! SQL for `task_checklists`. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::tasks::checklists::model::Checklist;

/// A task's checklists in order.
pub async fn list(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<Checklist>, sqlx::Error> {
    sqlx::query_file_as!(
        Checklist,
        "queries/tasks/checklists/checklists/list.sql",
        task_id,
    )
    .fetch_all(executor)
    .await
}

pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Checklist>, sqlx::Error> {
    sqlx::query_file_as!(
        Checklist,
        "queries/tasks/checklists/checklists/find.sql",
        id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn count(executor: impl PgExecutor<'_>, task_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/checklists/checklists/count.sql", task_id,)
        .fetch_one(executor)
        .await
}

/// Adds a checklist at the end of the task's checklists. The caller holds
/// the group lock, so two inserts never pick the same position.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    name: &str,
    created_by: Option<Uuid>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/checklists/checklists/insert.sql",
        task_id,
        name,
        created_by,
    )
    .fetch_one(executor)
    .await
}

pub async fn rename(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/checklists/checklists/rename.sql", id, name)
        .execute(executor)
        .await?;
    Ok(())
}

/// Deletes the checklist with its items.
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/checklists/checklists/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Gives the task's checklists positions 1, 2, ... in the order of `ids`.
pub async fn reorder(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/checklists/checklists/reorder.sql",
        task_id,
        ids,
    )
    .execute(executor)
    .await?;
    Ok(())
}
