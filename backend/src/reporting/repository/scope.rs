//! Lightweight lookups used to resolve a scope before its aggregates run.

use sqlx::PgExecutor;
use uuid::Uuid;

/// The group a sprint belongs to, if it exists.
pub async fn sprint_group(
    executor: impl PgExecutor<'_>,
    sprint_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/reporting/scope/sprint_group.sql", sprint_id)
        .fetch_optional(executor)
        .await
}

/// The group an epic belongs to, if it exists.
pub async fn epic_group(
    executor: impl PgExecutor<'_>,
    epic_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/reporting/scope/epic_group.sql", epic_id)
        .fetch_optional(executor)
        .await
}

/// The IANA time zone used to label a group's date-board buckets.
pub async fn group_time_zone(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<String, sqlx::Error> {
    sqlx::query_file_scalar!("queries/reporting/scope/group_time_zone.sql", group_id,)
        .fetch_one(executor)
        .await
}
