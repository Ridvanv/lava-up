//! Reading, creating and editing rows of `statuses`. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::statuses::model::{Status, StatusCategory};

/// Name of the unique index on status names per group.
pub const NAME_UNIQUE_INDEX: &str = "statuses_name_key";

/// A group's statuses in board order. `archived` selects archived statuses
/// instead of the active ones.
pub async fn list(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    archived: bool,
) -> Result<Vec<Status>, sqlx::Error> {
    sqlx::query_file_as!(
        Status,
        "queries/statuses/statuses/list.sql",
        group_id,
        archived,
    )
    .fetch_all(executor)
    .await
}

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Status>, sqlx::Error> {
    sqlx::query_file_as!(Status, "queries/statuses/statuses/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// The group's default status (every group has exactly one).
pub async fn default_of(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!("queries/statuses/statuses/default_of.sql", group_id,)
        .fetch_one(executor)
        .await
}

/// Every status of the group, archived ones included.
pub async fn count(executor: impl PgExecutor<'_>, group_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/statuses/statuses/count.sql", group_id,)
        .fetch_one(executor)
        .await
}

/// Adds a status at the end of the group's board. The caller holds the group
/// lock, so two inserts never pick the same position.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    name: &str,
    color: &str,
    category: StatusCategory,
    created_by: Option<Uuid>,
    requires_note: bool,
) -> Result<Status, sqlx::Error> {
    sqlx::query_file_as!(
        Status,
        "queries/statuses/statuses/insert.sql",
        group_id,
        name,
        color,
        category as StatusCategory,
        created_by,
        requires_note,
    )
    .fetch_one(executor)
    .await
}

/// Sets the given fields; `None` leaves a field unchanged.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: Option<&str>,
    color: Option<&str>,
    category: Option<StatusCategory>,
    requires_note: Option<bool>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/statuses/statuses/update.sql",
        id,
        name,
        color,
        category as Option<StatusCategory>,
        requires_note,
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn set_archived(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/statuses/statuses/set_archived.sql", id, archived,)
        .execute(executor)
        .await?;
    Ok(())
}

/// Foreign key from tasks; it refuses to delete a status that tasks still use.
pub const TASKS_FOREIGN_KEY: &str = "tasks_status_fkey";

/// Fails with a restrict violation ([`TASKS_FOREIGN_KEY`]) while tasks use
/// the status.
pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/statuses/statuses/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}
