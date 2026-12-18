//! Every timestamp in a response is an RFC 3339 string, as OpenAPI documents.
//! Without `time::serde::rfc3339` the `time` crate writes arrays, which broke
//! todo lists, templates, push devices and notifications for every client.

mod common;

use common::{TestApp, tasks::Board};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn assert_timestamp(body: &Value, field: &str) {
    let value = &body[field];
    assert!(
        value.as_str().is_some_and(|text| text.contains('T')),
        "{field} must be an RFC 3339 string, got {value}"
    );
}

#[sqlx::test]
async fn response_timestamps_are_rfc3339_strings(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let workspace = &board.workspace;

    let list = admin
        .post(
            &format!("/api/v1/workspaces/{workspace}/todo-lists"),
            json!({ "name": "Launch" }),
        )
        .await;
    list.assert_status(201);
    assert_timestamp(&list.body, "created_at");
    assert_timestamp(&list.body, "updated_at");
    let list_id = list.body["id"].as_str().unwrap_or_default().to_owned();

    let item = admin
        .post(
            &format!("/api/v1/todo-lists/{list_id}/items"),
            json!({ "text": "Ship it" }),
        )
        .await;
    item.assert_status(201);
    assert_timestamp(&item.body, "created_at");

    let template = admin
        .post(
            &format!("/api/v1/workspaces/{workspace}/templates"),
            json!({ "kind": "todo_list", "name": "Release", "payload": { "items": [] } }),
        )
        .await;
    template.assert_status(201);
    assert_timestamp(&template.body, "created_at");

    let device = admin
        .post(
            "/api/v1/push/devices",
            json!({ "platform": "ios", "token": "test-device-token" }),
        )
        .await;
    device.assert_status(200);
    assert_timestamp(&device.body, "last_seen_at");
    let preference = admin
        .put("/api/v1/push/preferences", json!({ "push_enabled": true }))
        .await;
    preference.assert_status(200);
    assert_timestamp(&preference.body, "updated_at");
}
