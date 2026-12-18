#![allow(
    clippy::unwrap_used,
    reason = "a panic in a test helper is a test failure"
)]

//! Regression: `UpdateTaskFieldValue` and its
//! conflict token. The token query read a column that did not exist, so every
//! call failed with `internal` after the value had already been written.

mod common;

use common::{
    TestApp,
    coedit::call,
    fields::{create, option_id},
    tasks::{Board, create as create_task},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

const METHOD: &str = "UpdateTaskFieldValue";

fn encoded(value: &Value) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(serde_json::to_vec(value).unwrap())
}

#[sqlx::test]
async fn text_and_label_values_are_versioned(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let task_id = create_task(&admin, &board.group, "Versioned").await;
    let note = create(&admin, &board.group, "Note", "text", &[]).await;
    let topics = create(&admin, &board.group, "Topics", "labels", &["Auth", "UI"]).await;
    let note_id = note["id"].as_str().unwrap();
    let topics_id = topics["id"].as_str().unwrap();

    let first = call(
        &admin,
        METHOD,
        json!({"taskId": task_id, "fieldId": note_id, "valueJson": encoded(&json!("draft"))}),
    )
    .await;
    first.assert_status(200);
    let token = first.message["updatedAt"].as_str().unwrap().to_owned();
    assert!(!token.is_empty());

    // The current token is accepted, a stale one is a conflict.
    let second = call(
        &admin,
        METHOD,
        json!({"taskId": task_id, "fieldId": note_id, "valueJson": encoded(&json!("final")), "expectedUpdatedAt": token}),
    )
    .await;
    second.assert_status(200);
    let stale = call(
        &admin,
        METHOD,
        json!({"taskId": task_id, "fieldId": note_id, "valueJson": encoded(&json!("lost")), "expectedUpdatedAt": "2000-01-01T00:00:00Z"}),
    )
    .await;
    // Conflicts map to `resource_exhausted` (live/rpc/errors.rs, unchanged contract).
    assert_eq!(stale.code(), "resource_exhausted", "{}", stale.message);

    // Labels (stored as rows of a set) carry a token as well.
    let labels = json!([option_id(&topics, "Auth"), option_id(&topics, "UI")]);
    let tagged = call(
        &admin,
        METHOD,
        json!({"taskId": task_id, "fieldId": topics_id, "valueJson": encoded(&labels)}),
    )
    .await;
    tagged.assert_status(200);
    assert!(!tagged.message["updatedAt"].as_str().unwrap().is_empty());
}
