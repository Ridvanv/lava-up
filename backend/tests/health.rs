//! The health endpoint, fallback and common HTTP behaviour.

mod common;

use common::TestApp;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn health_reports_database_redis_and_database_uptime(db: PgPool) {
    let response = TestApp::new(db).client().get("/").await;
    response.assert_status(200);
    assert!(response.headers.contains_key("x-request-id"));
    assert_eq!(response.body["status"], "ok");
    assert_eq!(response.body["database"], "ok");
    assert_eq!(response.body["redis"], "ok");
    let uptime = response.body["database_uptime_seconds"].as_i64().unwrap();
    assert!(uptime >= 0, "{uptime}");
}

#[sqlx::test]
async fn health_returns_503_with_the_same_shape_when_the_database_is_down(db: PgPool) {
    let app = TestApp::new(db.clone());
    db.close().await;
    let response = app.client().get("/").await;
    response.assert_status(503);
    assert_eq!(response.body["status"], "unavailable");
    assert_eq!(response.body["database"], "unavailable");
    assert!(response.body["database_uptime_seconds"].is_null());
}

#[sqlx::test]
async fn the_old_readiness_path_is_gone(db: PgPool) {
    let response = TestApp::new(db).client().get("/health/ready").await;
    response.assert_status(404);
}

#[sqlx::test]
async fn unknown_routes_return_json_404(db: PgPool) {
    let response = TestApp::new(db).client().get("/does-not-exist").await;
    response.assert_status(404);
    assert_eq!(response.error_code(), "not_found");
}

#[sqlx::test]
async fn responses_carry_security_headers(db: PgPool) {
    let response = TestApp::new(db).client().get("/").await;
    assert_eq!(response.headers["x-content-type-options"], "nosniff");
    assert_eq!(response.headers["x-frame-options"], "DENY");
    assert_eq!(response.headers["cache-control"], "no-store");
}

#[sqlx::test]
async fn malformed_json_returns_json_error(db: PgPool) {
    let client = TestApp::new(db).client();
    let response = client
        .post("/api/v1/auth/login", json!({ "email": "a@b.co" }))
        .await;
    response.assert_status(400);
    assert_eq!(response.error_code(), "bad_request");
}

#[sqlx::test]
async fn openapi_spec_is_served(db: PgPool) {
    let response = TestApp::new(db).client().get("/api/v1/openapi.json").await;
    response.assert_status(200);
    assert!(response.body["paths"]["/api/v1/auth/login"].is_object());
}

#[sqlx::test]
async fn exported_openapi_document_equals_the_served_one(db: PgPool) {
    let exported: serde_json::Value = serde_json::from_str(&lava_up::http::openapi_json()).unwrap();
    let response = TestApp::new(db).client().get("/api/v1/openapi.json").await;
    response.assert_status(200);
    assert_eq!(exported, response.body);
    // Deterministic: the SDK snapshot must not change between runs.
    assert_eq!(lava_up::http::openapi_json(), lava_up::http::openapi_json());
}
