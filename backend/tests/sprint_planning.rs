//! Planning tasks into sprints and back to the backlog, in bulk.

mod common;

use common::{
    TestApp,
    sprints::{backlog_of, create, create_active, sprint_activity, sprint_of, sprint_tasks},
    tasks::{Board, create as create_task, create_with, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn product_owners_plan_tasks_into_sprints_and_back(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (owner_id, owner) = app.logged_in("po@example.com", Role::ProductOwner).await;
    let board = Board::new(&admin).await;
    board.join(&admin, owner_id).await;
    let first = create(&admin, &board.group, "Sprint 1", owner_id).await;
    let second = create_active(&admin, &board.group, "Sprint 2", owner_id).await;
    let parent = create_task(&admin, &board.group, "Parent").await;
    let child = create_with(
        &admin,
        &board.group,
        json!({ "title": "Child", "parent_task_id": parent }),
    )
    .await;
    let child = child["id"].as_str().unwrap();
    let other = create_task(&admin, &board.group, "Other").await;

    // Bulk into a planned sprint; subtasks follow their parent.
    owner
        .post(
            &sprint_tasks(&first),
            json!({ "task_ids": [parent, other] }),
        )
        .await
        .assert_status(204);
    for planned in [parent.as_str(), child, other.as_str()] {
        assert_eq!(sprint_of(&owner, planned).await, first.as_str());
    }

    // On to another open sprint, then back to the backlog. Repeating is a no-op.
    owner
        .post(&sprint_tasks(&second), json!({ "task_ids": [parent] }))
        .await
        .assert_status(204);
    assert_eq!(sprint_of(&owner, child).await, second.as_str());
    let to_backlog = json!({ "task_ids": [parent, other] });
    owner
        .post(&backlog_of(&board.group), to_backlog.clone())
        .await
        .assert_status(204);
    owner
        .post(&backlog_of(&board.group), to_backlog)
        .await
        .assert_status(204);
    assert!(sprint_of(&owner, child).await.is_null());
    assert!(sprint_of(&owner, &other).await.is_null());

    // Each move is in the history, with the sprint each task came from.
    let history = sprint_activity(&app.db).await;
    assert_eq!(history.len(), 3 + 2 + 3);
    assert!(history.contains(&json!({ "from": first, "to": second })));
    assert!(history.contains(&json!({ "from": second, "to": null, "with_parent": parent })));
}

#[sqlx::test]
async fn invalid_plans_move_nothing(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let other_board = Board::new(&admin).await;
    let id = create(&admin, &board.group, "Sprint 1", lead_id).await;
    let parent = create_task(&admin, &board.group, "Parent").await;
    let child = create_with(
        &admin,
        &board.group,
        json!({ "title": "Child", "parent_task_id": parent }),
    )
    .await;
    let foreign = create_task(&admin, &other_board.group, "Theirs").await;
    let unknown = uuid::Uuid::now_v7().to_string();
    let path = sprint_tasks(&id);

    let too_many: Vec<String> = (0..101).map(|_| uuid::Uuid::now_v7().to_string()).collect();
    for task_ids in [
        json!([]),
        json!(too_many),
        json!([parent, parent]),
        json!([parent, child["id"]]),
        json!([parent, foreign]),
        json!([parent, unknown]),
    ] {
        let response = admin.post(&path, json!({ "task_ids": task_ids })).await;
        response.assert_status(422);
        assert!(response.body["error"]["fields"]["task_ids"].is_string());
    }
    assert!(sprint_of(&admin, &parent).await.is_null());

    let archived = create_task(&admin, &board.group, "Archived").await;
    admin
        .post(&format!("{}/archive", task(&archived)), json!({}))
        .await
        .assert_status(200);
    admin
        .post(&path, json!({ "task_ids": [parent, archived] }))
        .await
        .assert_status(409);
    assert!(sprint_of(&admin, &parent).await.is_null());
}

#[sqlx::test]
async fn only_backlog_managers_plan_and_only_in_visible_groups(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, stranger) = app.logged_in("po@example.com", Role::ProductOwner).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let id = create(&admin, &board.group, "Sprint 1", developer_id).await;
    let open = create_task(&admin, &board.group, "Open").await;
    let body = json!({ "task_ids": [open] });

    developer
        .post(&sprint_tasks(&id), body.clone())
        .await
        .assert_status(403);
    developer
        .post(&backlog_of(&board.group), body.clone())
        .await
        .assert_status(403);
    stranger
        .post(&sprint_tasks(&id), body.clone())
        .await
        .assert_status(404);
    stranger
        .post(&backlog_of(&board.group), body)
        .await
        .assert_status(404);
}
