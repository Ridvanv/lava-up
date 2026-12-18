//! Rows of `sprint_point_locks` and `backlog_point_locks`: who a sprint's or
//! a space backlog's story points are hidden from.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::sprints::model::PointLock;

/// Sets the people the sprint's points are hidden from. A new lock belongs to
/// `locked_by`; an existing one changes only if it is theirs. Returns `false`
/// when the sprint is locked by someone else (nothing written).
pub async fn upsert(
    executor: impl PgExecutor<'_>,
    sprint_id: Uuid,
    locked_by: Uuid,
    hidden_from: &[Uuid],
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/sprints/point_locks/upsert.sql",
        sprint_id,
        locked_by,
        hidden_from,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn delete(executor: impl PgExecutor<'_>, sprint_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/sprints/point_locks/delete.sql", sprint_id)
        .execute(executor)
        .await?;
    Ok(())
}

/// How many of the ids are existing users.
pub async fn count_users(executor: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/sprints/point_locks/count_users.sql", ids)
        .fetch_one(executor)
        .await
}

/// The lock of a space's backlog, if any.
pub async fn find_backlog(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Option<PointLock>, sqlx::Error> {
    sqlx::query_file_as!(
        PointLock,
        "queries/sprints/point_locks/backlog_find.sql",
        workspace_id,
    )
    .fetch_optional(executor)
    .await
}

/// Like [`upsert`], for a space's backlog.
pub async fn upsert_backlog(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    locked_by: Uuid,
    hidden_from: &[Uuid],
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/sprints/point_locks/backlog_upsert.sql",
        workspace_id,
        locked_by,
        hidden_from,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn delete_backlog(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/sprints/point_locks/backlog_delete.sql",
        workspace_id
    )
    .execute(executor)
    .await?;
    Ok(())
}
