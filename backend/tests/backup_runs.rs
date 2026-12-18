//! At most one backup runs at a time; interrupted runs do not block forever.

use lava_up::{backup::repository, db};
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test]
async fn a_second_running_backup_is_refused(db: PgPool) {
    repository::insert_run(&db, Uuid::now_v7(), "onedrive")
        .await
        .unwrap();
    let error = repository::insert_run(&db, Uuid::now_v7(), "onedrive")
        .await
        .unwrap_err();
    assert!(db::is_unique_violation(
        &error,
        "backup_runs_one_running_idx"
    ));
}

#[sqlx::test]
async fn interrupted_runs_are_failed_after_the_timeout(db: PgPool) {
    let run = repository::insert_run(&db, Uuid::now_v7(), "onedrive")
        .await
        .unwrap();
    assert_eq!(
        repository::fail_stale_runs(&db, "onedrive").await.unwrap(),
        0,
        "fresh runs stay"
    );

    sqlx::query("UPDATE ops.backup_runs SET started_at = now() - interval '7 hours' WHERE id = $1")
        .bind(run.id)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        repository::fail_stale_runs(&db, "onedrive").await.unwrap(),
        1
    );
    repository::insert_run(&db, Uuid::now_v7(), "onedrive")
        .await
        .unwrap();
}
