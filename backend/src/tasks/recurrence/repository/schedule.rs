//! Calendar helpers in the workspace's time zone, computed by PostgreSQL
//! (which knows the zone rules), so no date/time crate is needed.

use sqlx::PgExecutor;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

/// The workspace's time zone name, or `None` if the workspace does not exist.
pub async fn workspace_zone(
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

/// Today's date in the zone.
pub async fn local_today(executor: impl PgExecutor<'_>, zone: &str) -> Result<Date, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/recurrence/schedule/local_today.sql", zone)
        .fetch_one(executor)
        .await
}

/// The instant the zone's `day` begins (00:00 local time).
pub async fn local_midnight(
    executor: impl PgExecutor<'_>,
    zone: &str,
    day: Date,
) -> Result<OffsetDateTime, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/recurrence/schedule/local_midnight.sql",
        day,
        zone,
    )
    .fetch_one(executor)
    .await
}
