//! The notify action uses the existing notification service and typed event.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in an assertion helper is a test failure"
)]

mod common;

use common::{
    TestApp, automations as api, live as live_api,
    tasks::{self, Board},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

async fn kinds(client: &common::Client) -> Vec<String> {
    let page = client.get(live_api::NOTIFICATIONS).await;
    page.assert_status(200);
    page.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["kind"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test]
async fn notify_reaches_named_users_and_watchers(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (named_id, named) = app.logged_in("named@example.com", Role::Developer).await;
    let (watcher_id, watcher) = app.logged_in("watch@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, named_id).await;
    board.join(&admin, watcher_id).await;

    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Notify",
            "trigger": { "kind": "priority_changed" },
            "actions": [{
                "kind": "notify",
                "users": [named_id],
                "watchers": true
            }]
        }),
    )
    .await;
    let task = tasks::create(&admin, &board.group, "Announce").await;
    admin
        .put(&tasks::assignee(&task, watcher_id), json!({}))
        .await
        .assert_status(200);
    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;

    assert_eq!(kinds(&named).await, ["automation_triggered"]);
    assert!(
        kinds(&watcher)
            .await
            .contains(&"automation_triggered".to_owned())
    );
    assert_eq!(
        api::outcomes(&app.db, &id).await,
        [("succeeded".into(), None)]
    );

    // Replaying the job is a no-op: the run is already recorded.
    common::live::run_jobs(&app).await;
    assert_eq!(kinds(&named).await, ["automation_triggered"]);
    assert_eq!(api::outcomes(&app.db, &id).await.len(), 1);
}
