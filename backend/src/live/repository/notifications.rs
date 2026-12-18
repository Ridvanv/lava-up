//! SQL for the stored notifications that REST owns.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    live::model::{NewNotification, Notification},
    pagination::PageRequest,
};
// `sqlx` uses this type for the `kind` override in the queries below; the
// offline cache does not always show that use to the unused-import lint.
#[allow(unused_imports, reason = "named only in a SQL column type override")]
use crate::live::model::NotificationKind;

/// Inserts one notification. Returns the stored row, including its UUIDv7 id.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    new: &NewNotification,
) -> Result<Notification, sqlx::Error> {
    sqlx::query_file_as!(
        Notification,
        "queries/live/notifications/insert.sql",
        new.user_id,
        new.workspace_id,
        new.kind as NotificationKind,
        new.resource_type,
        new.resource_id,
        new.actor_id,
        new.title,
        new.body,
    )
    .fetch_one(executor)
    .await
}

/// One page of the user's notifications, newest first.
pub async fn list(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    page: PageRequest,
) -> Result<Vec<Notification>, sqlx::Error> {
    sqlx::query_file_as!(
        Notification,
        "queries/live/notifications/list.sql",
        user_id,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// Stored notifications after a reconnect cursor, oldest first, for replay.
pub async fn after(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    cursor: Uuid,
    limit: i64,
) -> Result<Vec<Notification>, sqlx::Error> {
    sqlx::query_file_as!(
        Notification,
        "queries/live/notifications/after.sql",
        user_id,
        cursor,
        limit,
    )
    .fetch_all(executor)
    .await
}

/// How many of the user's notifications are unread.
pub async fn unread_count(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/live/notifications/unread_count.sql", user_id,)
        .fetch_one(executor)
        .await
}

/// Marks one of the user's notifications read. `false` only when the row is
/// not theirs; an already-read row succeeds again without changing anything.
pub async fn mark_read(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let row = sqlx::query_file_scalar!("queries/live/notifications/mark_read.sql", user_id, id,)
        .fetch_optional(executor)
        .await?;
    Ok(row.is_some())
}

/// Marks all of the user's notifications read; returns how many changed.
pub async fn mark_all_read(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!("queries/live/notifications/mark_all_read.sql", user_id,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}
