//! REST reads and write state for stored notifications.

use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

use super::common::{
    TestApp, live as api, statuses,
    tasks::{Board, assignee_add, create, task},
};

/// Creates a board where `developer` receives two task notifications.
async fn board_with_notifications(app: &TestApp) -> (super::common::Client, String) {
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let id = create(&admin, &board.group, "Notify me").await;
    assignee_add(&admin, &id, developer_id).await;
    let workflow = statuses::list(&admin, &board.group).await;
    admin
        .patch(
            &task(&id),
            json!({ "status_id": statuses::id_of(&workflow, "In Progress") }),
        )
        .await
        .assert_status(200);
    (developer, id)
}

#[sqlx::test]
async fn notifications_are_private_and_read_state_is_idempotent(db: PgPool) {
    let app = TestApp::new(db);
    let (developer, _) = board_with_notifications(&app).await;
    let outsider = app
        .logged_in("outsider@example.com", Role::Developer)
        .await
        .1;

    let page = developer.get(api::NOTIFICATIONS).await;
    page.assert_status(200);
    let items = page.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["kind"], "task_status_changed");
    assert_eq!(items[1]["kind"], "task_assigned");
    assert!(items[0]["read_at"].is_null());

    assert_eq!(developer.get(api::UNREAD_COUNT).await.body["unread"], 2);
    assert!(
        outsider.get(api::NOTIFICATIONS).await.body["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(outsider.get(api::UNREAD_COUNT).await.body["unread"], 0);

    let id = items[0]["id"].as_str().unwrap();
    developer
        .post(&api::notification(id), json!({}))
        .await
        .assert_status(204);
    developer
        .post(&api::notification(id), json!({}))
        .await
        .assert_status(204);
    assert_eq!(developer.get(api::UNREAD_COUNT).await.body["unread"], 1);
    outsider
        .post(&api::notification(id), json!({}))
        .await
        .assert_status(404);

    developer
        .post(api::READ_ALL, json!({}))
        .await
        .assert_status(204);
    assert_eq!(developer.get(api::UNREAD_COUNT).await.body["unread"], 0);
}

#[sqlx::test]
async fn notification_pages_follow_a_cursor_and_reject_bad_input(db: PgPool) {
    let app = TestApp::new(db);
    let (developer, _) = board_with_notifications(&app).await;

    let first = developer
        .get(&format!("{}?limit=1", api::NOTIFICATIONS))
        .await;
    first.assert_status(200);
    assert_eq!(first.body["items"].as_array().unwrap().len(), 1);
    let cursor = first.body["next_cursor"].as_str().unwrap().to_owned();

    let second = developer
        .get(&format!("{}?limit=1&cursor={cursor}", api::NOTIFICATIONS))
        .await;
    second.assert_status(200);
    assert_ne!(first.body["items"][0]["id"], second.body["items"][0]["id"]);
    assert!(second.body["next_cursor"].is_null());

    developer
        .get(&format!("{}?cursor=nope", api::NOTIFICATIONS))
        .await
        .assert_status(422);
    developer
        .get(&format!("{}?limit=0", api::NOTIFICATIONS))
        .await
        .assert_status(422);
}
