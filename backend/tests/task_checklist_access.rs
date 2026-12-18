//! Who may change checklists: task editors, and item assignees for their
//! own items; assignees must be group members; archived tasks and limits.

mod common;

use common::{
    TestApp,
    checklists::{checklists_of, item, items_of, str_id},
    tasks::{Board, assignee, create, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn item_assignees_tick_off_their_items_and_must_be_group_members(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let task_id = create(&admin, &board.group, "Release").await;
    let list_id = str_id(
        &admin
            .post(&checklists_of(&task_id), json!({ "name": "Steps" }))
            .await
            .body,
    );

    // Assignees must be members of the task's group.
    let outsider = admin
        .post(
            &items_of(&list_id),
            json!({ "text": "Admin's", "assignee_id": admin_id }),
        )
        .await;
    outsider.assert_status(409);
    let mine = admin
        .post(
            &items_of(&list_id),
            json!({ "text": "Mine", "assignee_id": developer_id }),
        )
        .await;
    let mine_id = str_id(&mine.body["items"][0]);
    let other = admin
        .post(&items_of(&list_id), json!({ "text": "Other" }))
        .await;
    let other_id = str_id(&other.body["items"][1]);

    // The developer is not assigned to the task: only their own item, and only
    // its text and done state.
    developer
        .get(&checklists_of(&task_id))
        .await
        .assert_status(200);
    developer
        .patch(&item(&mine_id), json!({ "done": true }))
        .await
        .assert_status(200);
    developer
        .patch(&item(&mine_id), json!({ "assignee_id": null }))
        .await
        .assert_status(403);
    developer
        .patch(&item(&other_id), json!({ "done": true }))
        .await
        .assert_status(403);
    developer
        .post(&checklists_of(&task_id), json!({ "name": "Mine" }))
        .await
        .assert_status(403);

    // Assigned to the task, they manage its checklists.
    admin
        .put(&assignee(&task_id, developer_id), json!({}))
        .await
        .assert_status(200);
    developer
        .patch(&item(&other_id), json!({ "done": true }))
        .await
        .assert_status(200);

    // Leaving the group clears the item's assignee.
    admin
        .delete(&format!(
            "/api/v1/groups/{}/members/{developer_id}",
            board.group
        ))
        .await
        .assert_status(204);
    let lists = admin.get(&checklists_of(&task_id)).await;
    assert!(lists.body["items"][0]["items"][0]["assignee_id"].is_null());

    // Archived tasks are read-only; at most 20 checklists per task.
    for number in 1..20 {
        admin
            .post(
                &checklists_of(&task_id),
                json!({ "name": format!("List {number}") }),
            )
            .await
            .assert_status(201);
    }
    admin
        .post(&checklists_of(&task_id), json!({ "name": "One too many" }))
        .await
        .assert_status(409);
    admin
        .post(&format!("{}/archive", task(&task_id)), json!({}))
        .await
        .assert_status(200);
    admin
        .patch(&item(&mine_id), json!({ "done": false }))
        .await
        .assert_status(409);
}
