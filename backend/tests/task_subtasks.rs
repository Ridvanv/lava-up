//! Subtasks: tasks with a parent in the same group, nested to any depth
//! without cycles, archived and restored with their ancestors.

mod common;

use common::{
    TestApp,
    tasks::{Board, all_titles, create, create_with, id, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

fn subtasks_of(id: &str) -> String {
    format!("/api/v1/tasks/{id}/subtasks")
}

#[sqlx::test]
async fn subtasks_are_full_tasks_with_a_parent(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let parent = create(&admin, &board.group, "Login page").await;

    let first = create_with(
        &admin,
        &board.group,
        json!({ "title": "Form", "parent_task_id": parent, "priority": "urgent" }),
    )
    .await;
    assert_eq!(first["key"], "WEB-2");
    assert_eq!(first["parent_task_id"], parent.as_str());
    assert_eq!(first["status"]["name"], "To Do");
    create_with(
        &admin,
        &board.group,
        json!({ "title": "Errors", "parent_task_id": parent }),
    )
    .await;

    let parent_now = admin.get(&task(&parent)).await;
    assert_eq!(parent_now.body["subtask_count"], 2);
    assert_eq!(
        all_titles(&admin, &subtasks_of(&parent), 1).await,
        ["Form", "Errors"]
    );
    // Subtasks are edited like any task.
    let edited = admin
        .patch(&task(&id(&first)), json!({ "title": "Login form" }))
        .await;
    edited.assert_status(200);
    assert_eq!(edited.body["title"], "Login form");
}

#[sqlx::test]
async fn subtasks_nest_to_any_depth_in_their_group_without_cycles(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let other = Board::new(&admin).await;
    let under = |parent: &str, title: &str| json!({ "title": title, "parent_task_id": parent });
    let root = create(&admin, &board.group, "Root").await;
    let child = create_with(&admin, &board.group, under(&root, "Child")).await;
    let grandchild = create_with(&admin, &board.group, under(&id(&child), "Grandchild")).await;
    let deepest = create_with(&admin, &board.group, under(&id(&grandchild), "Deepest")).await;
    let depths: Vec<_> = [&child, &grandchild, &deepest]
        .iter()
        .map(|task| task["depth"].clone())
        .collect();
    assert_eq!(depths, [1, 2, 3]);
    assert_eq!(admin.get(&task(&root)).await.body["depth"], 0);
    let subtree = format!("{}?depth=all", subtasks_of(&root));
    assert_eq!(
        all_titles(&admin, &subtree, 1).await,
        ["Child", "Grandchild", "Deepest"]
    );
    assert_eq!(all_titles(&admin, &subtasks_of(&root), 10).await, ["Child"]);

    // Same group only; never under itself or its own subtree.
    let foreign = create(&admin, &other.group, "Elsewhere").await;
    let refused = admin
        .post(&common::tasks::tasks_of(&board.group), under(&foreign, "X"))
        .await;
    refused.assert_status(422);
    for new_parent in [&root, &id(&child), &id(&deepest)] {
        let cycle = admin
            .patch(&task(&root), json!({ "parent_task_id": new_parent }))
            .await;
        cycle.assert_status(422);
        assert!(cycle.body["error"]["fields"]["parent_task_id"].is_string());
    }

    // Moving a subtree carries its depths along.
    let loose = create(&admin, &board.group, "Loose").await;
    let moved = admin
        .patch(&task(&id(&child)), json!({ "parent_task_id": loose }))
        .await;
    moved.assert_status(200);
    assert_eq!(moved.body["depth"], 1);
    let promoted = admin
        .patch(&task(&id(&grandchild)), json!({ "parent_task_id": null }))
        .await;
    assert_eq!(promoted.body["depth"], 0);
    assert_eq!(admin.get(&task(&id(&deepest))).await.body["depth"], 1);

    // The database refuses a cycle on its own, too.
    let cycle = sqlx::query("UPDATE tasks.tasks SET parent_task_id = $2 WHERE id = $1")
        .bind(uuid::Uuid::parse_str(&id(&grandchild)).unwrap())
        .bind(uuid::Uuid::parse_str(&id(&deepest)).unwrap())
        .execute(&app.db)
        .await;
    let error = cycle.unwrap_err().to_string();
    assert!(error.contains("own subtask"), "{error}");
}

#[sqlx::test]
async fn subtask_points_roll_up_to_the_parent_at_any_depth(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let parent = create_with(
        &admin,
        &board.group,
        json!({ "title": "Checkout", "story_points": 1 }),
    )
    .await;
    let parent = id(&parent);
    let form = create_with(
        &admin,
        &board.group,
        json!({ "title": "Form", "parent_task_id": parent, "story_points": 5 }),
    )
    .await;
    create_with(
        &admin,
        &board.group,
        json!({ "title": "Errors", "parent_task_id": parent, "story_points": 3 }),
    )
    .await;
    // A subtask of a subtask counts too; an unestimated one adds nothing.
    create_with(
        &admin,
        &board.group,
        json!({ "title": "Field", "parent_task_id": id(&form), "story_points": 2 }),
    )
    .await;
    create_with(
        &admin,
        &board.group,
        json!({ "title": "Copy", "parent_task_id": parent }),
    )
    .await;

    let parent_now = admin.get(&task(&parent)).await;
    // The parent's own estimate stays its own; the subtasks' points come separately.
    assert_eq!(parent_now.body["story_points"], 1);
    assert_eq!(parent_now.body["subtask_points"], 10);
    assert_eq!(admin.get(&task(&id(&form))).await.body["subtask_points"], 2);

    // Archiving a subtask takes its subtree out of the sum.
    admin
        .post(&format!("{}/archive", task(&id(&form))), json!({}))
        .await
        .assert_status(200);
    assert_eq!(admin.get(&task(&parent)).await.body["subtask_points"], 3);
}
