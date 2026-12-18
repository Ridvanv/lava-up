//! SQL for a workspace's time zone.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Whether PostgreSQL knows the zone name (its IANA time zone database).
pub async fn is_known(executor: impl PgExecutor<'_>, name: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/workspaces/time_zone/is_known.sql", name)
        .fetch_one(executor)
        .await
}

/// The workspace's time zone, or `None` if it does not exist.
pub async fn time_zone(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/recurrence/schedule/workspace_zone.sql",
        workspace_id
    )
    .fetch_optional(executor)
    .await
}

pub async fn set_time_zone(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    name: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/workspaces/time_zone/set_time_zone.sql",
        workspace_id,
        name,
    )
    .execute(executor)
    .await?;
    Ok(())
}
