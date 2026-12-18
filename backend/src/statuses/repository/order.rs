//! The default status and the board order. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Unsets the group's default status. Call [`set_default`] in the same
/// transaction: a group without a default fails at commit.
pub async fn clear_default(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/statuses/order/clear_default.sql", group_id,)
        .execute(executor)
        .await?;
    Ok(())
}

/// Makes the status its group's default. Call [`clear_default`] first: the
/// one-default index is checked row by row.
pub async fn set_default(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/statuses/order/set_default.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Ids of the group's active statuses, in no particular order.
pub async fn active_ids(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/statuses/order/active_ids.sql", group_id,)
        .fetch_all(executor)
        .await
}

/// Renumbers the group's statuses 1, 2, 3, ...: the active ones in the order
/// of `active_order`, then the archived ones in their previous order. The
/// position constraint is deferred, so the swap happens in one statement.
pub async fn reorder(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    active_order: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/statuses/order/reorder.sql", group_id, active_order,)
        .execute(executor)
        .await?;
    Ok(())
}
