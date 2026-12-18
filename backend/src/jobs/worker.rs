//! The in-process worker: claims due jobs, runs them, and records the outcome.
//! A failed job is retried with exponential backoff until its attempts run
//! out, then it stays `failed` with its last error.

use std::{sync::Arc, time::Duration};

use sqlx::PgPool;
use tokio_util::{sync::CancellationToken, task::TaskTracker};

use super::{
    model::Job,
    repository::{self, ClaimedRow},
};
use crate::infra::BoxFuture;

const POLL_INTERVAL: Duration = Duration::from_secs(5);
const BATCH_SIZE: i64 = 20;
/// Rounds one pass may run. A chain of jobs longer than this continues on the
/// next poll, so one pass can never keep the worker busy forever.
const MAX_ROUNDS: usize = 100;
/// Finished jobs kept this long, for looking at what ran; then they are deleted.
const FINISHED_RETENTION: Duration = Duration::from_secs(7 * 24 * 3600);
const PRUNE_BATCH: i64 = 1_000;
/// Long enough for any handler to finish; a longer run is retried.
const LEASE: Duration = Duration::from_secs(300);
const BASE_RETRY_SECONDS: u64 = 30;
const MAX_RETRY_SECONDS: u64 = 3600;

/// Runs one job. An error is recorded and the job is retried later.
pub trait Handler: Send + Sync {
    fn handle<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, anyhow::Result<()>>;
}

/// What one run did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RunReport {
    pub succeeded: u64,
    /// Failed but queued again.
    pub retried: u64,
    /// Failed for good.
    pub failed: u64,
}

/// Runs the due jobs until none is due. Jobs a handler queues while running
/// (a chain, such as a schedule) are picked up in the same run.
pub async fn run_pending(db: &PgPool, handler: &dyn Handler) -> Result<RunReport, sqlx::Error> {
    let mut report = RunReport::default();
    for _ in 0..MAX_ROUNDS {
        let claimed = repository::claim(db, BATCH_SIZE, LEASE).await?;
        if claimed.is_empty() {
            return Ok(report);
        }
        for row in claimed {
            process(db, handler, row, &mut report).await?;
        }
    }
    tracing::warn!(
        rounds = MAX_ROUNDS,
        "job pass stopped at its round limit; the rest runs on the next poll"
    );
    Ok(report)
}

/// Deletes the jobs that finished more than `FINISHED_RETENTION` ago, in
/// batches. Their unique keys become free again, which is safe: occurrence
/// numbers only grow, so no key is ever queued twice.
pub async fn prune_finished(db: &PgPool) -> Result<u64, sqlx::Error> {
    let cutoff = time::OffsetDateTime::now_utc() - FINISHED_RETENTION;
    let mut total = 0;
    loop {
        let deleted = repository::delete_finished(db, cutoff, PRUNE_BATCH).await?;
        total += deleted;
        if deleted < u64::try_from(PRUNE_BATCH).unwrap_or(0) {
            return Ok(total);
        }
    }
}

async fn process(
    db: &PgPool,
    handler: &dyn Handler,
    row: ClaimedRow,
    report: &mut RunReport,
) -> Result<(), sqlx::Error> {
    let outcome = match Job::decode(row.kind, row.payload.0) {
        Ok(job) => handler
            .handle(&job)
            .await
            .map_err(|error| format!("{error:#}")),
        Err(error) => Err(format!("invalid payload: {error}")),
    };
    match outcome {
        Ok(()) => {
            repository::succeed(db, row.id).await?;
            report.succeeded += 1;
        }
        Err(message) => {
            let retry_after = retry_delay(row.attempts);
            repository::fail(db, row.id, &message, retry_after).await?;
            if row.attempts >= row.max_attempts {
                report.failed += 1;
                tracing::error!(job_id = %row.id, attempts = row.attempts, error = %message, "job failed for good");
            } else {
                report.retried += 1;
                tracing::warn!(job_id = %row.id, attempts = row.attempts, error = %message, "job failed, will retry");
            }
        }
    }
    Ok(())
}

/// The wait before retry number `attempts`: 30 s, 60 s, 120 s, ... up to an hour.
pub fn retry_delay(attempts: i32) -> Duration {
    let exponent = u32::try_from(attempts.clamp(1, 16) - 1).unwrap_or(0);
    let seconds = BASE_RETRY_SECONDS
        .saturating_mul(2_u64.saturating_pow(exponent))
        .min(MAX_RETRY_SECONDS);
    Duration::from_secs(seconds)
}

/// Runs the worker until shutdown, polling for due jobs. Started with the
/// app, like the cleanup job.
pub fn spawn(
    tasks: &TaskTracker,
    shutdown: CancellationToken,
    db: PgPool,
    handler: Arc<dyn Handler>,
) {
    tasks.spawn(async move {
        let mut ticker = tokio::time::interval(POLL_INTERVAL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                () = shutdown.cancelled() => break,
                _ = ticker.tick() => {}
            }
            if let Err(error) = run_pending(&db, handler.as_ref()).await {
                tracing::error!(error = %error, "job worker run failed");
            }
        }
        tracing::debug!("job worker stopped");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_back_off_and_are_capped() {
        assert_eq!(retry_delay(1), Duration::from_secs(30));
        assert_eq!(retry_delay(2), Duration::from_secs(60));
        assert_eq!(retry_delay(3), Duration::from_secs(120));
        assert_eq!(retry_delay(20), Duration::from_secs(3600));
    }
}
