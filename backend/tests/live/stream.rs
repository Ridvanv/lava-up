//! Connect `Watch`: replay, fan-out, cursors and transport checks.

use std::time::Duration;

use axum::http::StatusCode;
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::common::{
    TestApp,
    live::{self as rpc, ORIGIN},
    statuses,
    tasks::{Board, assignee_add, create, task},
};

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

/// A stream message with a notification payload.
fn notification(event: &Value) -> &Value {
    &event["event"]["notification"]
}

/// Connect keeps streaming errors on the wire: HTTP 200 plus an end-stream
/// envelope with a canonical code.
async fn assert_error(stream: &mut rpc::WatchStream, code: &str) {
    let body = stream.next().await;
    let actual = body["error"]["code"]
        .as_str()
        .or_else(|| body["code"].as_str())
        .unwrap_or_default();
    assert_eq!(actual, code, "{body}");
}

#[sqlx::test]
async fn watch_replays_after_a_cursor_and_fans_out_only_to_recipients(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (outsider_id, outsider) = app.logged_in("other@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    board.join(&admin, outsider_id).await;
    let id = create(&admin, &board.group, "Live task").await;

    let mut watched = rpc::watch(&developer, "").await;
    let mut other = rpc::watch(&outsider, "").await;
    assignee_add(&admin, &id, developer_id).await;

    let assigned = watched.next().await;
    assert!(text(&notification(&assigned)["kind"]).contains("TASK_ASSIGNED"));
    let assigned_cursor = text(&assigned["cursor"]);
    assert_eq!(notification(&assigned)["id"], assigned_cursor);
    let hint = watched.next().await;
    assert!(hint["event"]["taskChanged"].is_object());
    assert!(
        tokio::time::timeout(Duration::from_millis(200), other.next())
            .await
            .is_err(),
        "a non-recipient must not receive task events"
    );

    let workflow = statuses::list(&admin, &board.group).await;
    admin
        .patch(
            &task(&id),
            json!({ "status_id": statuses::id_of(&workflow, "In Progress") }),
        )
        .await
        .assert_status(200);
    let changed = watched.next().await;
    assert!(text(&notification(&changed)["kind"]).contains("TASK_STATUS_CHANGED"));
    let changed_cursor = text(&changed["cursor"]);
    assert_ne!(changed_cursor, assigned_cursor);
    assert!(watched.next().await["event"]["taskChanged"].is_object());
    assert!(
        tokio::time::timeout(Duration::from_millis(200), other.next())
            .await
            .is_err()
    );

    drop(watched);
    tokio::time::sleep(Duration::from_millis(20)).await;
    let mut resumed = rpc::watch(&developer, &assigned_cursor).await;
    let replayed = resumed.next().await;
    assert_eq!(replayed["cursor"], changed_cursor);
    assert_eq!(notification(&replayed)["id"], changed_cursor);
}

#[sqlx::test]
async fn watch_checks_credentials_origin_and_cursors(db: PgPool) {
    let app = TestApp::new(db);
    let (_, developer) = app.logged_in("dev@example.com", Role::Developer).await;

    let mut anonymous = rpc::watch_with(&app.client(), "", ORIGIN, None, false).await;
    assert_error(&mut anonymous, "unauthenticated").await;

    let mut wrong_origin = rpc::watch_with(&developer, "", "http://evil.test", None, true).await;
    assert_error(&mut wrong_origin, "permission_denied").await;

    let mut bad_cursor = rpc::watch(&developer, "not-a-uuid").await;
    assert_error(&mut bad_cursor, "invalid_argument").await;

    let tokens = app.native().login("dev@example.com").await;
    let token = format!("Bearer {}", text(&tokens["access_token"]));
    let native = rpc::watch_with(&app.client(), "", "http://evil.test", Some(&token), false).await;
    assert_eq!(native.status, StatusCode::OK);
    drop(native);

    let first = rpc::watch(&developer, "").await;
    let mut duplicate = rpc::watch(&developer, "").await;
    assert_error(&mut duplicate, "resource_exhausted").await;
    drop(first);
}
