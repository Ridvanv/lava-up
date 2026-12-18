//! Starting and completing sprints, and subtasks following their parent's sprint.

mod common;

use common::{
    TestApp,
    sprints::{complete, create, put_in_sprint, sprint, sprint_of, start},
    tasks::{Board, create as create_task, create_with, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn sprints_go_from_planned_to_active_to_completed(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let first = create(&admin, &board.group, "Sprint 1", lead_id).await;
    let second = create(&admin, &board.group, "Sprint 2", lead_id).await;

    admin
        .post(&complete(&first), json!({}))
        .await
        .assert_status(409);
    let started = admin.post(&start(&first), json!({})).await;
    started.assert_status(200);
    assert_eq!(started.body["status"], "active");
    assert!(started.body["started_at"].is_string());
    let again = admin.post(&start(&first), json!({})).await;
    assert_eq!(again.body["started_at"], started.body["started_at"]);

    // Several sprints of one group can be active at once.
    admin
        .post(&start(&second), json!({}))
        .await
        .assert_status(200);

    let completed = admin.post(&complete(&first), json!({})).await;
    completed.assert_status(200);
    assert_eq!(completed.body["status"], "completed");
    assert!(completed.body["completed_at"].is_string());
    assert_eq!(admin.get(&sprint(&second)).await.body["status"], "active");

    // Completed sprints are final and read-only.
    admin
        .post(&complete(&first), json!({}))
        .await
        .assert_status(409);
    admin
        .post(&start(&first), json!({}))
        .await
        .assert_status(409);
    admin
        .patch(&sprint(&first), json!({ "name": "Renamed" }))
        .await
        .assert_status(409);
}

#[sqlx::test]
async fn subtasks_always_share_their_parents_sprint(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let id = create(&admin, &board.group, "Sprint 1", lead_id).await;
    let parent = create_task(&admin, &board.group, "Parent").await;
    put_in_sprint(&app.db, &parent, &id).await;

    // New subtasks and tasks moved under the parent join its sprint; a task
    // moved out keeps it until it is planned elsewhere.
    let child = create_with(
        &admin,
        &board.group,
        json!({ "title": "Child", "parent_task_id": parent }),
    )
    .await;
    let child = child["id"].as_str().unwrap();
    assert_eq!(sprint_of(&admin, child).await, id.as_str());
    let backlog = create_task(&admin, &board.group, "Backlog").await;
    assert!(sprint_of(&admin, &backlog).await.is_null());
    admin
        .patch(&task(&backlog), json!({ "parent_task_id": child }))
        .await
        .assert_status(200);
    assert_eq!(sprint_of(&admin, &backlog).await, id.as_str());

    // The database refuses a subtask in another sprint than its parent.
    sqlx::query!(
        "UPDATE tasks.tasks SET sprint_id = NULL WHERE id = $1",
        child.parse::<uuid::Uuid>().unwrap()
    )
    .execute(&app.db)
    .await
    .unwrap();
    assert_eq!(sprint_of(&admin, child).await, id.as_str());
}

#[sqlx::test]
async fn concurrent_completions_complete_a_sprint_once(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let id = create(&admin, &board.group, "Sprint 1", lead_id).await;
    admin.post(&start(&id), json!({})).await.assert_status(200);

    let path = complete(&id);
    let (first, second) = tokio::join!(admin.post(&path, json!({})), admin.post(&path, json!({})),);
    let mut statuses = [first.status, second.status];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409]);
}
