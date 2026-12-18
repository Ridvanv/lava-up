//! Audiences for task, sprint and automation events.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Everyone who should hear about a task change: its creator, assignees and
/// watchers. De-duplicated, so each user gets one event.
pub async fn task_recipients(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/live/recipients/task_recipients.sql", task_id,)
        .fetch_all(executor)
        .await
}

/// Named users who may see the task, plus its watchers when requested.
/// An automation cannot notify someone outside the rule's group.
pub async fn automation_recipients(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    group_id: Uuid,
    users: &[Uuid],
    watchers: bool,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/live/recipients/automation_recipients.sql",
        task_id,
        group_id,
        users,
        watchers,
    )
    .fetch_all(executor)
    .await
}

/// Task created for one occurrence of a recurrence series.
pub async fn occurrence_task(
    executor: impl PgExecutor<'_>,
    series_id: Uuid,
    occurrence_no: i32,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/live/recipients/occurrence_task.sql",
        series_id,
        occurrence_no,
    )
    .fetch_optional(executor)
    .await
}

/// All active members of a group, for sprint hints.
pub async fn group_recipients(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/live/recipients/group_recipients.sql", group_id,)
        .fetch_all(executor)
        .await
}
