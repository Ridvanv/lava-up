//! SQL for the activity rows that start automations and for due-date scans.

use serde_json::json;
use sqlx::PgExecutor;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use crate::tasks::model::{ActivityKind, NewActivity};

use super::super::model::Automation;

/// A committed activity row with the group and workspace it belongs to.
#[derive(Debug, Clone)]
pub struct ActivitySource {
    pub id: Uuid,
    pub task_id: Uuid,
    pub group_id: Uuid,
    pub workspace_id: Uuid,
    pub kind: ActivityKind,
    pub details: serde_json::Value,
    pub occurred_at: OffsetDateTime,
    pub chain_depth: i32,
    pub automation_id: Option<Uuid>,
}

/// Newest activity id at rule-creation time. Seeds the rule's high-water mark;
/// delivery filtering itself uses the rule's creation time.
pub async fn latest_id(executor: impl PgExecutor<'_>) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/automations/activity/latest_id.sql")
        .fetch_optional(executor)
        .await
}

/// Active workspaces that need a daily due-date scan.
pub async fn active_workspaces(executor: impl PgExecutor<'_>) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/automations/activity/active_workspaces.sql")
        .fetch_all(executor)
        .await
}

/// Loads one activity row. Its job key makes this a one-time read in practice.
pub async fn source(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<ActivitySource>, sqlx::Error> {
    sqlx::query_file_as!(
        ActivitySource,
        "queries/automations/activity/source.sql",
        id,
    )
    .fetch_optional(executor)
    .await
}

/// Records one local due-date event, at most once per task/day/offset. The
/// insert trigger queues the activity job that runs the matching rules.
pub async fn record_due_date(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    day: Date,
    offset_days: i32,
) -> Result<Option<Uuid>, sqlx::Error> {
    let entry = NewActivity::new(
        ActivityKind::DueDateReached,
        json!({ "day": day.to_string(), "offset_days": offset_days }),
    );
    sqlx::query_file_scalar!(
        "queries/automations/activity/record_due_date.sql",
        task_id,
        entry.kind as ActivityKind,
        entry.details,
    )
    .fetch_optional(executor)
    .await
}

/// Active tasks of an active group whose due date falls on the given local day.
pub async fn due_on(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    day: Date,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/automations/activity/due_on.sql", workspace_id, day,)
        .fetch_all(executor)
        .await
}

/// Rules already matched this activity, so a retried job is a no-op.
pub async fn has_run(
    executor: impl PgExecutor<'_>,
    automation: &Automation,
    key: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/automations/activity/has_run.sql",
        automation.id,
        key,
    )
    .fetch_one(executor)
    .await
    .map(|found| found.unwrap_or(false))
}
