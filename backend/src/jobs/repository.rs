//! SQL for the job queue. No business rules here.

use std::time::Duration;

use sqlx::{PgExecutor, types::Json};
use time::OffsetDateTime;
use uuid::Uuid;

use super::model::{Job, JobKind};

/// A job claimed by a worker.
#[derive(Debug, Clone)]
pub struct ClaimedRow {
    pub id: Uuid,
    pub kind: JobKind,
    pub payload: Json<serde_json::Value>,
    /// Attempts made, including this one.
    pub attempts: i32,
    pub max_attempts: i32,
}

/// Queues `job` to run at `run_at` (now when `None`). A job with a key that
/// was queued before is not queued again.
pub async fn enqueue(
    executor: impl PgExecutor<'_>,
    job: &Job,
    unique_key: &str,
    run_at: Option<OffsetDateTime>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/jobs/enqueue.sql",
        job.kind() as JobKind,
        job.payload(),
        unique_key,
        run_at,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Claims up to `batch` due jobs for `lease` seconds. `FOR UPDATE SKIP LOCKED`
/// keeps concurrent workers from taking the same job; a job whose lease has
/// expired (a crashed worker) is claimable again.
pub async fn claim(
    executor: impl PgExecutor<'_>,
    batch: i64,
    lease: Duration,
) -> Result<Vec<ClaimedRow>, sqlx::Error> {
    sqlx::query_file_as!(
        ClaimedRow,
        "queries/jobs/claim.sql",
        batch,
        lease.as_secs_f64(),
    )
    .fetch_all(executor)
    .await
}

/// Deletes up to `batch` jobs that finished before `cutoff`; returns how many.
pub async fn delete_finished(
    executor: impl PgExecutor<'_>,
    cutoff: OffsetDateTime,
    batch: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!("queries/jobs/delete_finished.sql", cutoff, batch,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}

pub async fn succeed(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/jobs/succeed.sql", id,)
        .execute(executor)
        .await?;
    Ok(())
}

/// Records a failed attempt: retried after `retry_after`, or failed for good
/// once the attempts are used up.
pub async fn fail(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    error: &str,
    retry_after: Duration,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/jobs/fail.sql",
        id,
        error,
        retry_after.as_secs_f64(),
    )
    .execute(executor)
    .await?;
    Ok(())
}
