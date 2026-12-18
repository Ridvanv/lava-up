//! Domain hooks: committed changes become notifications after their write.

use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

use super::common::{
    Client, TestApp,
    collaboration::add_comment,
    live::{self as api, run_jobs},
    recurrence::make_jobs_due,
    tasks::{Board, assignee_add, create},
    tracking,
};

/// The kinds of a caller's stored notifications, newest first.
async fn kinds(client: &Client) -> Vec<String> {
    let page = client.get(api::NOTIFICATIONS).await;
    page.assert_status(200);
    page.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["kind"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test]
async fn comments_notify_watchers_and_mentions_reach_others(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (colleague_id, colleague) = app.logged_in("ana@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    board.join(&admin, colleague_id).await;
    let id = create(&admin, &board.group, "Discuss").await;
    assignee_add(&admin, &id, developer_id).await;

    add_comment(&admin, &id, &format!("Hello <@{colleague_id}>")).await;

    assert_eq!(
        kinds(&developer).await,
        ["comment_created", "task_assigned"]
    );
    assert_eq!(kinds(&colleague).await, ["mention_created"]);
    assert!(kinds(&admin).await.is_empty(), "the actor is not notified");
}

#[sqlx::test]
async fn a_running_timer_reminds_its_owner_only_after_the_job_runs(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let id = create(&admin, &board.group, "Timed").await;
    tracking::start(&developer, &id).await;

    assert!(kinds(&developer).await.is_empty());
    make_jobs_due(&app).await;
    run_jobs(&app).await;
    assert_eq!(kinds(&developer).await, ["timer_reminder"]);
    assert!(kinds(&admin).await.is_empty());

    // The reminder goes away once the entry has ended, even if the job runs again.
    let entries = developer.get(&tracking::task_entries(&id)).await;
    let entry_id = entries.body["items"][0]["id"].as_str().unwrap();
    developer
        .post(&tracking::stop(entry_id), json!({}))
        .await
        .assert_status(200);
    make_jobs_due(&app).await;
    run_jobs(&app).await;
    assert_eq!(kinds(&developer).await, ["timer_reminder"]);
}
