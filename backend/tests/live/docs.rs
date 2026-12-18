//! The OpenAPI document describes every REST operation and links the RPC contract.

use sqlx::PgPool;

use super::common::TestApp;

#[sqlx::test]
async fn openapi_documents_notifications_and_the_proto_contract(db: PgPool) {
    let response = TestApp::new(db).client().get("/api/v1/openapi.json").await;
    response.assert_status(200);
    for path in [
        "/api/v1/notifications",
        "/api/v1/notifications/unread-count",
        "/api/v1/notifications/{id}/read",
        "/api/v1/notifications/read-all",
    ] {
        assert!(
            response.body["paths"][path].is_object(),
            "missing OpenAPI path {path}"
        );
    }
    assert!(
        response.body["tags"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tag| tag["name"] == "notifications")
    );
    let description = response.body["info"]["description"].as_str().unwrap();
    assert!(description.contains("backend/proto/lavaup/live/v1/live.proto"));
    assert!(description.contains("/api/v1/rpc"));
}
