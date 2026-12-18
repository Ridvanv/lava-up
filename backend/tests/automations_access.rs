//! Run history and dry runs are private to people who can see the group.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in an assertion helper is a test failure"
)]

mod common;

use common::{
    TestApp, automations as api,
    tasks::{self, Board},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn outsiders_cannot_read_runs_or_dry_run(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (_, outsider) = app.logged_in("out@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Private runs",
            "trigger": { "kind": "priority_changed" },
            "actions": [{ "kind": "post_comment", "body": "Seen" }]
        }),
    )
    .await;
    let task = tasks::create(&admin, &board.group, "Private").await;
    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_eq!(api::outcomes(&app.db, &id).await.len(), 1);

    outsider.get(&api::runs(&id)).await.assert_status(404);
    outsider
        .get(&api::task_runs(&task))
        .await
        .assert_status(404);
    outsider
        .post(&api::test(&id), json!({ "task_id": task }))
        .await
        .assert_status(404);
}
