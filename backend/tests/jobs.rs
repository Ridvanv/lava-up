//! The job queue: a key queues a job once, due jobs run, and failures are
//! retried and finally recorded as failed.

mod common;

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use common::TestApp;
use lava_up::{
    infra::BoxFuture,
    jobs::{self, Handler, Job, OccurrenceJob},
};
use sqlx::PgPool;
use uuid::Uuid;

/// A job of any kind, for the queue's own behaviour.
fn occurrence_job() -> Job {
    Job::RecurrenceOccurrence(OccurrenceJob {
        series_id: Uuid::now_v7(),
        occurrence_no: 2,
        schedule_version: 1,
    })
}

struct Counting {
    runs: Arc<AtomicUsize>,
}

impl Handler for Counting {
    fn handle<'a>(&'a self, _job: &'a Job) -> BoxFuture<'a, anyhow::Result<()>> {
        Box::pin(async move {
            self.runs.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
    }
}

struct Failing;

impl Handler for Failing {
    fn handle<'a>(&'a self, _job: &'a Job) -> BoxFuture<'a, anyhow::Result<()>> {
        Box::pin(async { Err(anyhow::anyhow!("boom")) })
    }
}

async fn make_due(db: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query!("UPDATE ops.jobs SET run_at = clock_timestamp() WHERE status = 'queued'")
        .execute(db)
        .await?;
    Ok(())
}

#[sqlx::test]
async fn a_key_queues_a_job_once(db: PgPool) {
    jobs::enqueue(&db, &occurrence_job(), "same-key", None)
        .await
        .unwrap();
    jobs::enqueue(&db, &occurrence_job(), "same-key", None)
        .await
        .unwrap();
    let queued = sqlx::query_scalar!("SELECT count(*) AS \"count!\" FROM ops.jobs")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(queued, 1);
}

#[sqlx::test]
async fn due_jobs_run_once_and_are_marked_succeeded(db: PgPool) {
    jobs::enqueue(&db, &occurrence_job(), "once", None)
        .await
        .unwrap();
    let runs = Arc::new(AtomicUsize::new(0));
    let handler = Counting { runs: runs.clone() };

    let first = jobs::run_pending(&db, &handler).await.unwrap();
    assert_eq!(first.succeeded, 1);
    let second = jobs::run_pending(&db, &handler).await.unwrap();
    assert_eq!(second.succeeded, 0);
    assert_eq!(runs.load(Ordering::SeqCst), 1);

    let row = sqlx::query!("SELECT status::text AS \"status!\", finished_at FROM ops.jobs")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(row.status, "succeeded");
    assert!(row.finished_at.is_some());
}

#[sqlx::test]
async fn jobs_in_the_future_wait(db: PgPool) {
    let later = time::OffsetDateTime::now_utc() + time::Duration::hours(2);
    jobs::enqueue(&db, &occurrence_job(), "later", Some(later))
        .await
        .unwrap();
    let report = jobs::run_pending(
        &db,
        &Counting {
            runs: Arc::new(AtomicUsize::new(0)),
        },
    )
    .await
    .unwrap();
    assert_eq!(report.succeeded, 0);
}

#[sqlx::test]
async fn failures_are_retried_with_backoff_then_fail_for_good(db: PgPool) {
    jobs::enqueue(&db, &occurrence_job(), "failing", None)
        .await
        .unwrap();

    // The first failure is retried later, not right away.
    let first = jobs::run_pending(&db, &Failing).await.unwrap();
    assert_eq!(first.retried, 1);
    let waiting = sqlx::query!(
        "SELECT status::text AS \"status!\", attempts, last_error, run_at FROM ops.jobs"
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(waiting.status, "queued");
    assert_eq!(waiting.attempts, 1);
    assert_eq!(waiting.last_error.as_deref(), Some("boom"));
    assert!(waiting.run_at > time::OffsetDateTime::now_utc());

    // Each retry is due again; the fifth attempt (the default maximum) fails for good.
    for _ in 0..4 {
        make_due(&db).await.unwrap();
        jobs::run_pending(&db, &Failing).await.unwrap();
    }
    let failed =
        sqlx::query!("SELECT status::text AS \"status!\", attempts, finished_at FROM ops.jobs")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(failed.status, "failed");
    assert_eq!(failed.attempts, 5);
    assert!(failed.finished_at.is_some());
}

#[sqlx::test]
async fn the_app_state_hands_its_recurrence_service_to_the_worker(db: PgPool) {
    let app = TestApp::new(db);
    // A job for a series that does not exist is done (nothing to create).
    jobs::enqueue(&app.db, &occurrence_job(), "missing-series", None)
        .await
        .unwrap();
    common::recurrence::run_jobs(&app).await;
    let status = sqlx::query_scalar!("SELECT status::text AS \"status!\" FROM ops.jobs")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(status, "succeeded");
}
