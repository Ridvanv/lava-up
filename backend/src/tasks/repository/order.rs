//! Positions of tasks among their siblings. No business rules here.
//!
//! Siblings are the top-level tasks of a group (`parent = None`) or the
//! subtasks of one parent. They are ordered by `(position, id)`; positions
//! are gap-based, so a move usually rewrites one row.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Space between positions handed out to new tasks and after a renumbering.
pub const POSITION_GAP: i64 = 1024;

/// The position after the last sibling.
pub async fn end_position(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    parent_task_id: Option<Uuid>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/order/end_position.sql",
        group_id,
        parent_task_id,
        POSITION_GAP,
    )
    .fetch_one(executor)
    .await
}

/// Positions around the slot right after `after` (or the first slot when
/// `after` is `None`), ignoring the task being moved: `(lower, upper)`.
/// `lower` is `None` for the first slot, `upper` is `None` for the last.
pub async fn slot(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    parent_task_id: Option<Uuid>,
    moving_id: Uuid,
    after: Option<Uuid>,
) -> Result<(Option<i64>, Option<i64>), sqlx::Error> {
    let row = sqlx::query_file!(
        "queries/tasks/order/slot.sql",
        group_id,
        parent_task_id,
        moving_id,
        after,
    )
    .fetch_one(executor)
    .await?;
    Ok((row.lower, row.upper))
}

/// Gives the siblings (except the task being moved) fresh positions
/// `GAP, 2 × GAP, ...` in their current order.
pub async fn renumber(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    parent_task_id: Option<Uuid>,
    moving_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/order/renumber.sql",
        group_id,
        parent_task_id,
        moving_id,
        POSITION_GAP,
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn set_position(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    position: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/order/set_position.sql", id, position)
        .execute(executor)
        .await?;
    Ok(())
}
