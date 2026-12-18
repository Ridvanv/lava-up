//! Limits and validation: malformed, oversized and too-fast updates.

use base64::Engine as _;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::fixture::{Editor, Fixture};
use crate::common::coedit as rpc;

async fn update_count(fixture: &Fixture) -> i64 {
    sqlx::query_scalar!(
        "SELECT COUNT(*) FROM docs.doc_page_updates WHERE page_id = $1",
        Uuid::parse_str(&fixture.page_id).unwrap()
    )
    .fetch_one(&fixture.app.db)
    .await
    .unwrap()
    .unwrap_or(0)
}

fn update(page_id: &str, connection_id: &str, bytes: &[u8]) -> serde_json::Value {
    json!({
        "page_id": page_id,
        "connection_id": connection_id,
        "update": base64::engine::general_purpose::STANDARD.encode(bytes),
    })
}

#[sqlx::test]
async fn malformed_and_oversized_updates_store_nothing(db: PgPool) {
    let fixture = Fixture::new(db).await;
    let connection_id = rpc::connection();
    fixture.subscribe(&fixture.first.1, &connection_id).await;
    let before = update_count(&fixture).await;

    let malformed = rpc::call(
        &fixture.first.1,
        "DocUpdate",
        update(&fixture.page_id, &connection_id, &[0xff, 0xff, 0xff]),
    )
    .await;
    assert_eq!(malformed.code(), "invalid_argument", "{malformed:?}");
    assert_eq!(update_count(&fixture).await, before);

    // Under the HTTP cap but far larger than a cursor or a real Yjs diff.
    let junk = vec![0xff; 900 * 1024];
    let junk_response = rpc::call(
        &fixture.first.1,
        "DocUpdate",
        update(&fixture.page_id, &connection_id, &junk),
    )
    .await;
    assert_eq!(
        junk_response.code(),
        "invalid_argument",
        "{junk_response:?}"
    );
    assert_eq!(update_count(&fixture).await, before);

    // Above the RPC body cap: rejected before the handler runs.
    let huge = vec![0u8; 2 * 1024 * 1024];
    let huge_response = rpc::call(
        &fixture.first.1,
        "DocUpdate",
        update(&fixture.page_id, &connection_id, &huge),
    )
    .await;
    assert!(!huge_response.status.is_success(), "{huge_response:?}");
    assert_eq!(update_count(&fixture).await, before);
}

#[sqlx::test]
async fn a_connection_is_limited_to_twenty_updates_per_second(db: PgPool) {
    let fixture = Fixture::new(db).await;
    let mut editor = Editor::join(&fixture, &fixture.first.1).await;
    for index in 0..20 {
        let response = editor.edit(&format!("{index} ")).await;
        assert_eq!(response["code"], serde_json::Value::Null, "{response}");
    }
    let refused = editor.edit("over the limit").await;
    assert_eq!(refused["code"], "invalid_argument", "{refused}");
}

#[sqlx::test]
async fn unary_writes_require_csrf_and_a_session(db: PgPool) {
    let fixture = Fixture::new(db).await;
    let connection_id = rpc::connection();
    fixture.subscribe(&fixture.first.1, &connection_id).await;

    let no_csrf = rpc::call_without_csrf(
        &fixture.first.1,
        "DocUpdate",
        update(&fixture.page_id, &connection_id, &[0]),
    )
    .await;
    assert_eq!(no_csrf.code(), "unauthenticated", "{no_csrf:?}");

    let anonymous = rpc::call_without_csrf(
        &fixture.app.client(),
        "DocSubscribe",
        rpc::target(&fixture.page_id, &connection_id),
    )
    .await;
    assert_eq!(anonymous.code(), "unauthenticated", "{anonymous:?}");
}
