//! SQL for `task_activity` (append only). No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::tasks::model::{ActivityKind, NewActivity};

/// Records one entry for one task. `None` means the system actor.
pub async fn record(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    actor_id: Option<Uuid>,
    activity: &NewActivity,
) -> Result<(), sqlx::Error> {
    record_for_all(executor, &[task_id], actor_id, activity).await
}

/// Records the same entry for several tasks in one statement (e.g. a parent
/// and the subtasks archived with it). Automation metadata is always written
/// with the entry, so a derived chain can be traced back to its rule.
pub async fn record_for_all(
    executor: impl PgExecutor<'_>,
    task_ids: &[Uuid],
    actor_id: Option<Uuid>,
    activity: &NewActivity,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/activity/record_for_all.sql",
        task_ids,
        activity.kind as ActivityKind,
        actor_id,
        activity.automation_id,
        activity.chain_depth,
        activity.details,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// One entry of a task's history, with the actor's name.
#[derive(Debug, Clone)]
pub struct ActivityEntry {
    pub id: Uuid,
    pub kind: ActivityKind,
    pub actor_id: Option<Uuid>,
    pub actor_name: Option<String>,
    pub occurred_at: time::OffsetDateTime,
    pub details: serde_json::Value,
}

/// A task's history, oldest first (UUIDv7 ids), after the cursor. Fetches
/// one extra row so the caller can tell whether another page exists.
pub async fn list(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    page: crate::pagination::PageRequest,
) -> Result<Vec<ActivityEntry>, sqlx::Error> {
    sqlx::query_file_as!(
        ActivityEntry,
        "queries/tasks/activity/list.sql",
        task_id,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}
