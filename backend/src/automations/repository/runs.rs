//! SQL for `automation_runs`. No business rules here.

use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    automations::model::{AutomationRun, NewRun, RunOutcome},
    pagination::PageRequest,
};

/// Inserts one run. The unique key makes a retried job write it only once;
/// `None` means it was already recorded.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    new: &NewRun,
) -> Result<Option<AutomationRun>, sqlx::Error> {
    let error = new.error.as_deref();
    sqlx::query_file_as!(
        AutomationRun,
        "queries/automations/runs/insert.sql",
        new.automation_id,
        new.task_id,
        new.source_activity_id,
        new.idempotency_key,
        new.chain_depth,
        new.outcome as RunOutcome,
        error,
    )
    .fetch_optional(executor)
    .await
}

/// Runs of one rule, newest first, continuing after the cursor id.
pub async fn of_automation(
    executor: impl PgExecutor<'_>,
    automation_id: Uuid,
    page: PageRequest,
) -> Result<Vec<AutomationRun>, sqlx::Error> {
    sqlx::query_file_as!(
        AutomationRun,
        "queries/automations/runs/of_automation.sql",
        automation_id,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// Runs of one task, newest first, continuing after the cursor id.
pub async fn of_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    page: PageRequest,
) -> Result<Vec<AutomationRun>, sqlx::Error> {
    sqlx::query_file_as!(
        AutomationRun,
        "queries/automations/runs/of_task.sql",
        task_id,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// Attempts of one rule on one task in the current rate-limit window.
pub async fn count_since(
    executor: impl PgExecutor<'_>,
    automation_id: Uuid,
    task_id: Uuid,
    since: OffsetDateTime,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/automations/runs/count_since.sql",
        automation_id,
        task_id,
        since,
    )
    .fetch_one(executor)
    .await
}

/// Successful runs of one rule on one task (for "once per task" rules).
pub async fn count_succeeded(
    executor: impl PgExecutor<'_>,
    automation_id: Uuid,
    task_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/automations/runs/count_succeeded.sql",
        automation_id,
        task_id,
    )
    .fetch_one(executor)
    .await
}

/// Deletes up to `batch` runs that finished before `cutoff`.
pub async fn delete_before(
    executor: impl PgExecutor<'_>,
    cutoff: OffsetDateTime,
    batch: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!("queries/automations/runs/delete_before.sql", cutoff, batch,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}
