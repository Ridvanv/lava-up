//! Worker safety: loop depth, rate limits, archived targets, retries and
//! isolated failures. The triggering change stays committed in every case.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in an assertion helper is a test failure"
)]

mod common;
#[path = "automation_execution/failures.rs"]
mod failures;

use common::{
    TestApp, automations as api,
    tasks::{self, Board},
};
use lava_up::{
    jobs::{self, Job},
    users::model::Role,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

fn comment() -> serde_json::Value {
    json!({ "kind": "post_comment", "body": "Fired" })
}

async fn activity_id(db: &PgPool, task_id: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM tasks.task_activity WHERE task_id = $1 ORDER BY id DESC LIMIT 1",
    )
    .bind(Uuid::parse_str(task_id).unwrap())
    .fetch_one(db)
    .await
    .unwrap()
}

#[sqlx::test]
async fn chains_stop_at_depth_three(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Grow",
            "trigger": { "kind": "task_created" },
            "actions": [{ "kind": "create_subtask", "title": "Child" }]
        }),
    )
    .await;
    let root = tasks::create(&admin, &board.group, "Root").await;
    common::live::run_jobs(&app).await;

    let outcomes = api::outcomes(&app.db, &id).await;
    assert_eq!(outcomes.len(), 4);
    assert_eq!(outcomes[3].0, "skipped");
    assert!(
        outcomes[3]
            .1
            .as_deref()
            .is_some_and(|e| e.contains("depth 3"))
    );
    let depths: Vec<i32> = sqlx::query_scalar(
        "SELECT chain_depth FROM tasks.task_activity WHERE automation_id = $1 ORDER BY id",
    )
    .bind(Uuid::parse_str(&id).unwrap())
    .fetch_all(&app.db)
    .await
    .unwrap();
    assert_eq!(depths, [1, 2, 3]);
    assert!(admin.get(&tasks::task(&root)).await.status == 200);
}

#[sqlx::test]
async fn each_rule_limits_a_task_to_twenty_runs_per_minute(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let config = |name| {
        json!({
            "name": name,
            "trigger": { "kind": "priority_changed" },
            "actions": [comment()]
        })
    };
    let first = api::create(&admin, &board.group, config("Often")).await;
    let second = api::create(&admin, &board.group, config("Also often")).await;
    let task = tasks::create(&admin, &board.group, "Often").await;
    for priority in ["high", "low"].into_iter().cycle().take(24) {
        admin
            .patch(&tasks::task(&task), json!({ "priority": priority }))
            .await
            .assert_status(200);
    }
    common::live::run_jobs(&app).await;
    for id in [first, second] {
        let outcomes = api::outcomes(&app.db, &id).await;
        assert_eq!(outcomes.len(), 24);
        assert_eq!(
            outcomes.iter().filter(|row| row.0 == "succeeded").count(),
            20
        );
        assert_eq!(outcomes.iter().filter(|row| row.0 == "skipped").count(), 4);
    }
}

#[sqlx::test]
async fn duplicate_jobs_record_one_run(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Once",
            "trigger": { "kind": "task_created" },
            "actions": [comment()]
        }),
    )
    .await;
    let task = tasks::create(&admin, &board.group, "Once").await;
    let activity = activity_id(&app.db, &task).await;
    let job = Job::AutomationActivity(jobs::AutomationActivityJob {
        activity_id: activity,
    });
    jobs::enqueue(&app.db, &job, "same-key", None)
        .await
        .unwrap();
    jobs::enqueue(&app.db, &job, "same-key", None)
        .await
        .unwrap();
    jobs::enqueue(&app.db, &job, "other-key", None)
        .await
        .unwrap();
    common::live::run_jobs(&app).await;
    assert_eq!(api::outcomes(&app.db, &id).await.len(), 1);
}

#[sqlx::test]
async fn a_new_rule_does_not_replay_earlier_activity(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let task = tasks::create(&admin, &board.group, "Before the rule").await;
    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "From now on",
            "trigger": { "kind": "priority_changed" },
            "actions": [comment()]
        }),
    )
    .await;
    common::live::run_jobs(&app).await;
    assert!(api::outcomes(&app.db, &id).await.is_empty());

    admin
        .patch(&tasks::task(&task), json!({ "priority": "low" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_eq!(api::outcomes(&app.db, &id).await.len(), 1);
}
