//! Comments on tasks: mentions, editing, deleting and moderation.

mod common;

use common::{
    TestApp,
    collaboration::{add_comment, comment, comments_of, user_ids, watchers_of},
    tasks::{Board, create, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn members_comment_and_mention_people_who_can_see_the_task(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (colleague_id, _) = app.logged_in("ana@example.com", Role::Developer).await;
    let outsider_id = app
        .create_user("outsider@example.com", Role::Developer)
        .await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    board.join(&admin, colleague_id).await;
    let id = create(&admin, &board.group, "Login").await;

    let body = format!(
        "<@{colleague_id}> and <@{admin_id}> please look; not <@{outsider_id}> or <@{}>",
        uuid::Uuid::now_v7()
    );
    let created = add_comment(&developer, &id, &body).await;
    assert_eq!(created["author"]["user_id"], developer_id.to_string());
    assert_eq!(created["body"], body.as_str());
    let mut mentioned: Vec<String> = created["mentions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|mention| mention["user_id"].as_str().unwrap().to_owned())
        .collect();
    mentioned.sort();
    let mut expected = vec![colleague_id.to_string(), admin_id.to_string()];
    expected.sort();
    assert_eq!(mentioned, expected);
    assert!(created["edited_at"].is_null());

    // The commenter now watches the task.
    let watchers = developer.get(&watchers_of(&id)).await;
    assert!(user_ids(&watchers.body).contains(&developer_id.to_string()));

    // Editing re-reads the mentions; the list is oldest first and pages.
    let comment_id = created["id"].as_str().unwrap();
    let edited = developer
        .patch(&comment(comment_id), json!({ "body": "Never mind" }))
        .await;
    edited.assert_status(200);
    assert!(edited.body["edited_at"].is_string());
    assert_eq!(edited.body["mentions"], json!([]));
    add_comment(&admin, &id, "Second").await;
    let page = developer
        .get(&format!("{}?limit=1", comments_of(&id)))
        .await;
    assert_eq!(page.body["items"][0]["body"], "Never mind");
    assert!(page.body["next_cursor"].is_string());

    let invalid = developer
        .post(&comments_of(&id), json!({ "body": "  " }))
        .await;
    invalid.assert_status(422);
}

#[sqlx::test]
async fn authors_edit_and_delete_their_own_comments_and_admins_moderate(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let (_, stranger) = app.logged_in("po@example.com", Role::ProductOwner).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    board.join(&admin, manager_id).await;
    let id = create(&admin, &board.group, "Login").await;
    let first = add_comment(&developer, &id, "Mine").await;
    let first = first["id"].as_str().unwrap();
    let second = add_comment(&developer, &id, "Also mine").await;
    let second = second["id"].as_str().unwrap();

    manager
        .patch(&comment(first), json!({ "body": "Theirs now" }))
        .await
        .assert_status(403);
    manager.delete(&comment(first)).await.assert_status(403);
    admin
        .patch(&comment(first), json!({ "body": "Admin text" }))
        .await
        .assert_status(403);
    stranger.get(&comments_of(&id)).await.assert_status(404);
    stranger.delete(&comment(first)).await.assert_status(404);

    developer.delete(&comment(first)).await.assert_status(204);
    admin.delete(&comment(second)).await.assert_status(204);
    developer.delete(&comment(second)).await.assert_status(404);

    admin
        .post(&format!("{}/archive", task(&id)), json!({}))
        .await
        .assert_status(200);
    developer
        .post(&comments_of(&id), json!({ "body": "Too late" }))
        .await
        .assert_status(409);
}
