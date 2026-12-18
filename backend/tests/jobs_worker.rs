//! The worker's bounds and the job table's retention: a chain of jobs is
//! cut at its round limit, and finished jobs are deleted after a week.

mod common;

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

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

/// A handler that queues the next job of an endless chain, each one due at once.
struct Chaining {
    db: PgPool,
    next: Arc<AtomicUsize>,
}

impl Handler for Chaining {
    fn handle<'a>(&'a self, _job: &'a Job) -> BoxFuture<'a, anyhow::Result<()>> {
        Box::pin(async move {
            let number = self.next.fetch_add(1, Ordering::SeqCst);
            jobs::enqueue(
                &self.db,
                &occurrence_job(),
                &format!("chain-{number}"),
                None,
            )
            .await?;
            Ok(())
        })
    }
}

#[sqlx::test]
async fn one_pass_stops_at_its_round_limit_and_the_rest_waits_for_the_next(db: PgPool) {
    jobs::enqueue(&db, &occurrence_job(), "chain-start", None)
        .await
        .unwrap();
    let handler = Chaining {
        db: db.clone(),
        next: Arc::new(AtomicUsize::new(0)),
    };
    let report = jobs::run_pending(&db, &handler).await.unwrap();
    assert_eq!(report.succeeded, 100, "MAX_ROUNDS jobs, one per round");
    let queued =
        sqlx::query_scalar!("SELECT count(*) AS \"count!\" FROM ops.jobs WHERE status = 'queued'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(queued, 1, "the chain continues on the next poll");
}

#[sqlx::test]
async fn finished_jobs_are_deleted_after_a_week_and_queued_ones_stay(db: PgPool) {
    let old = time::OffsetDateTime::now_utc() - time::Duration::days(8);
    let recent = time::OffsetDateTime::now_utc() - time::Duration::days(1);
    jobs::enqueue(&db, &occurrence_job(), "old", None)
        .await
        .unwrap();
    jobs::enqueue(&db, &occurrence_job(), "recent", None)
        .await
        .unwrap();
    jobs::enqueue(&db, &occurrence_job(), "waiting", None)
        .await
        .unwrap();
    sqlx::query!(
        "UPDATE ops.jobs SET status = 'succeeded', finished_at = $2 WHERE unique_key = $1",
        "old",
        old,
    )
    .execute(&db)
    .await
    .unwrap();
    sqlx::query!(
        "UPDATE ops.jobs SET status = 'succeeded', finished_at = $2 WHERE unique_key = $1",
        "recent",
        recent,
    )
    .execute(&db)
    .await
    .unwrap();

    let report = lava_up::maintenance::run_once(&db).await.unwrap();
    assert_eq!(report.jobs, 1);
    let left =
        sqlx::query_scalar!("SELECT unique_key AS \"key!\" FROM ops.jobs ORDER BY unique_key")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(left, ["recent", "waiting"]);
}
