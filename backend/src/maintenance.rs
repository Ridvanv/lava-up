//! Background cleanup ("garbage collection") of data that is no longer useful.
//!
//! Runs at startup and then every hour until shutdown:
//! - sessions whose refresh token expired more than a day ago,
//! - account tokens used or expired more than a day ago,
//! - pending 2FA logins (challenges) expired more than a day ago,
//! - finished background jobs older than a week,
//! - expired in-memory rate-limit windows.
//!
//! Deletes run in small batches so they never hold long locks.

use std::{sync::Arc, time::Duration};

use sqlx::PgPool;
use time::OffsetDateTime;
use tokio_util::{sync::CancellationToken, task::TaskTracker};

use crate::{auth, automations, db, infra::rate_limit::RateLimiter, jobs, users};

const INTERVAL: Duration = Duration::from_secs(3600);
/// Kept briefly after expiry so late reuse of a rotated refresh token is still detected.
const SESSION_GRACE_PERIOD: Duration = Duration::from_secs(24 * 3600);
/// Automation run history is kept for 90 days.
const RUN_RETENTION: Duration = Duration::from_secs(90 * 24 * 3600);
const BATCH_SIZE: i64 = 1_000;

pub fn spawn(
    tasks: &TaskTracker,
    shutdown: CancellationToken,
    db: PgPool,
    limiter: Arc<dyn RateLimiter>,
) {
    tasks.spawn(async move {
        let mut ticker = tokio::time::interval(INTERVAL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                () = shutdown.cancelled() => break,
                _ = ticker.tick() => {}
            }
            limiter.prune();
            if let Err(error) = run_once(&db).await {
                tracing::error!(error = %error, "maintenance run failed");
            }
        }
        tracing::debug!("maintenance task stopped");
    });
}

/// One cleanup pass. Public so tests (and a future CLI command) can run it directly.
pub async fn run_once(db: &PgPool) -> Result<CleanupReport, sqlx::Error> {
    let mut report = CleanupReport::default();
    loop {
        let deleted = auth::repository::delete_stale_sessions(
            db,
            db::interval(SESSION_GRACE_PERIOD),
            BATCH_SIZE,
        )
        .await?;
        report.sessions += deleted;
        if deleted < BATCH_SIZE.unsigned_abs() {
            break;
        }
    }
    loop {
        let deleted = users::repository::delete_stale_tokens(db, BATCH_SIZE).await?;
        report.tokens += deleted;
        if deleted < BATCH_SIZE.unsigned_abs() {
            break;
        }
    }
    loop {
        let deleted = auth::repository::delete_stale_challenges(db, BATCH_SIZE).await?;
        report.challenges += deleted;
        if deleted < BATCH_SIZE.unsigned_abs() {
            break;
        }
    }
    report.jobs = jobs::prune_finished(db).await?;
    loop {
        let deleted = automations::repository::runs::delete_before(
            db,
            OffsetDateTime::now_utc() - RUN_RETENTION,
            BATCH_SIZE,
        )
        .await?;
        report.automation_runs += deleted;
        if deleted < BATCH_SIZE.unsigned_abs() {
            break;
        }
    }
    if report.sessions + report.tokens + report.challenges + report.jobs + report.automation_runs
        > 0
    {
        tracing::info!(
            sessions = report.sessions,
            tokens = report.tokens,
            challenges = report.challenges,
            jobs = report.jobs,
            automation_runs = report.automation_runs,
            "cleanup done"
        );
    }
    Ok(report)
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CleanupReport {
    pub sessions: u64,
    pub tokens: u64,
    pub challenges: u64,
    pub jobs: u64,
    pub automation_runs: u64,
}
