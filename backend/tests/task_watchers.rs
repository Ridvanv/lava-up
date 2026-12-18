//! Watchers and the task history.

mod common;

use common::{
    TestApp,
    collaboration::{activity_kinds, activity_of, add_comment, user_ids, watchers_of},
    groups::group_member,
    tasks::{Board, assignee, create, task, task_tag},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn creators_assignees_and_commenters_watch_and_members_follow_themselves(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (reader_id, reader) = app.logged_in("po@example.com", Role::ProductOwner).await;
    let board = Board::new(&admin).await;
    for user in [manager_id, developer_id, reader_id] {
        board.join(&admin, user).await;
    }
    let id = create(&manager, &board.group, "Login").await;
    manager
        .put(&assignee(&id, developer_id), json!({}))
        .await
        .assert_status(200);
    let watching = user_ids(&reader.get(&watchers_of(&id)).await.body);
    assert_eq!(watching.len(), 2);
    assert!(
        watching.contains(&manager_id.to_string()) && watching.contains(&developer_id.to_string())
    );

    let me = format!("{}/me", watchers_of(&id));
    reader.put(&me, json!({})).await.assert_status(200);
    reader.put(&me, json!({})).await.assert_status(200);
    assert_eq!(user_ids(&reader.get(&watchers_of(&id)).await.body).len(), 3);
    let after = reader.delete(&me).await;
    assert_eq!(user_ids(&after.body).len(), 2);

    // Admins outside the group cannot watch; leaving the group unwatches.
    admin.put(&me, json!({})).await.assert_status(409);
    add_comment(&admin, &id, "Admin comment").await;
    admin
        .delete(&group_member(&board.group, developer_id))
        .await
        .assert_status(204);
    let left = user_ids(&manager.get(&watchers_of(&id)).await.body);
    assert_eq!(left, [manager_id.to_string()]);
    developer.get(&watchers_of(&id)).await.assert_status(404);
}

#[sqlx::test]
async fn the_history_lists_every_change_in_order(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (_, stranger) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, admin_id).await;
    let id = create(&admin, &board.group, "Login").await;
    admin
        .patch(
            &task(&id),
            json!({ "title": "Log in", "description": "Steps" }),
        )
        .await
        .assert_status(200);
    let bug = common::tags::create(&admin, &board.workspace, "Bug").await;
    admin
        .put(&task_tag(&id, &bug), json!({}))
        .await
        .assert_status(200);
    admin.delete(&task_tag(&id, &bug)).await.assert_status(200);
    let note = add_comment(&admin, &id, "Noted").await;
    admin
        .delete(&format!(
            "/api/v1/comments/{}",
            note["id"].as_str().unwrap()
        ))
        .await
        .assert_status(204);

    assert_eq!(
        activity_kinds(&admin, &id).await,
        [
            "created",
            "title_changed",
            "description_changed",
            "tag_added",
            "tag_removed",
            "comment_added",
            "comment_deleted",
        ]
    );
    let page = admin.get(&format!("{}?limit=2", activity_of(&id))).await;
    let entries = page.body["items"].as_array().unwrap();
    assert_eq!(
        entries[1]["details"],
        json!({ "from": "Login", "to": "Log in" })
    );
    assert_eq!(entries[1]["actor"]["user_id"], admin_id.to_string());
    let cursor = page.body["next_cursor"].as_str().unwrap();
    let rest = admin
        .get(&format!("{}?limit=2&cursor={cursor}", activity_of(&id)))
        .await;
    assert_eq!(rest.body["items"][0]["kind"], "description_changed");
    stranger.get(&activity_of(&id)).await.assert_status(404);
}
