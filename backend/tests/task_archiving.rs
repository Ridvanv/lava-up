//! Archiving, restoring and deleting tasks with subtasks: archiving reaches
//! every level, restoring brings back what was archived with the task, and a
//! subtask waits for its archived ancestors.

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
async fn archiving_reaches_every_level_and_ancestors_restore_first(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let root = create(&admin, &board.group, "Root").await;
    let child = id(&create_with(&admin, &board.group, json!({ "parent_task_id": root })).await);
    let grandchild =
        id(&create_with(&admin, &board.group, json!({ "parent_task_id": child })).await);

    admin
        .post(&format!("{}/archive", task(&root)), json!({}))
        .await
        .assert_status(200);
    assert!(admin.get(&task(&grandchild)).await.body["archived_at"].is_string());
    admin
        .post(&format!("{}/restore", task(&grandchild)), json!({}))
        .await
        .assert_status(409);
    admin
        .post(&format!("{}/restore", task(&root)), json!({}))
        .await
        .assert_status(200);
    assert!(admin.get(&task(&grandchild)).await.body["archived_at"].is_null());

    admin.delete(&task(&root)).await.assert_status(204);
    admin.get(&task(&grandchild)).await.assert_status(404);
}

#[sqlx::test]
async fn archiving_a_parent_archives_its_subtasks_and_restoring_restores_them(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let parent = create(&admin, &board.group, "Parent").await;
    let kept = id(&create_with(
        &admin,
        &board.group,
        json!({ "title": "Kept", "parent_task_id": parent }),
    )
    .await);
    let earlier = id(&create_with(
        &admin,
        &board.group,
        json!({ "title": "Earlier", "parent_task_id": parent }),
    )
    .await);
    let archive = |id: &str| format!("{}/archive", task(id));
    let restore = |id: &str| format!("{}/restore", task(id));

    admin
        .post(&archive(&earlier), json!({}))
        .await
        .assert_status(200);
    let archived = admin.post(&archive(&parent), json!({})).await;
    archived.assert_status(200);
    assert!(archived.body["archived_at"].is_string());
    assert!(admin.get(&task(&kept)).await.body["archived_at"].is_string());
    let path = format!("{}?top_level=true", common::tasks::tasks_of(&board.group));
    assert!(all_titles(&admin, &path, 10).await.is_empty());

    // Archived tasks are read-only; a subtask waits for its parent.
    admin
        .patch(&task(&kept), json!({ "title": "Changed" }))
        .await
        .assert_status(409);
    admin
        .post(&restore(&kept), json!({}))
        .await
        .assert_status(409);
    admin
        .post(
            &common::tasks::tasks_of(&board.group),
            json!({ "title": "Late", "parent_task_id": parent }),
        )
        .await
        .assert_status(409);

    admin
        .post(&restore(&parent), json!({}))
        .await
        .assert_status(200);
    assert!(admin.get(&task(&kept)).await.body["archived_at"].is_null());
    // The subtask archived on its own before stays archived.
    assert!(admin.get(&task(&earlier)).await.body["archived_at"].is_string());
    let archived_list = format!("{}?archived=true", subtasks_of(&parent));
    assert_eq!(all_titles(&admin, &archived_list, 10).await, ["Earlier"]);

    let activity: Vec<String> = sqlx::query_scalar(
        "SELECT kind::text FROM tasks.task_activity WHERE task_id = $1 ORDER BY id",
    )
    .bind(uuid::Uuid::parse_str(&kept).unwrap())
    .fetch_all(&app.db)
    .await
    .unwrap();
    assert_eq!(activity, ["created", "archived", "restored"]);

    // Deleting the parent deletes its subtasks.
    admin.delete(&task(&parent)).await.assert_status(204);
    admin.get(&task(&kept)).await.assert_status(404);
}
