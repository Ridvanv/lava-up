//! Unary Connect uses a plain JSON body (no envelope framing) with the same
//! Origin/CSRF rules as REST. `Watch` framing stays in `live.rs`.

use std::sync::Arc;

use axum::{
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt as _;
use serde_json::{Value, json};
use tower::ServiceExt as _;
use uuid::Uuid;

use super::{Client, TestApp};

pub const PREFIX: &str = "/api/v1/rpc/lavaup.live.v1.LiveService/";
pub const ORIGIN: &str = "http://app.test";

/// One unary response. `message` is the decoded response fields; `error` is
/// the Connect error body when the call failed.
#[derive(Debug)]
pub struct RpcResponse {
    pub status: StatusCode,
    pub message: Value,
    pub headers: HeaderMap,
    pub raw: Vec<u8>,
}

impl RpcResponse {
    pub fn assert_status(&self, status: u16) {
        assert_eq!(self.status.as_u16(), status, "body: {}", self.message);
    }

    pub fn code(&self) -> &str {
        self.message["code"].as_str().unwrap_or_default()
    }

    pub fn sequence(&self) -> u64 {
        sequence(&self.message)
    }

    pub fn bytes(&self, field: &str) -> Vec<u8> {
        // Proto JSON uses lowerCamel names; accept the schema name as well.
        let camel = snake_to_camel(field);
        self.message[field]
            .as_str()
            .or_else(|| self.message[camel].as_str())
            .and_then(|text| base64_decode(text).ok())
            .unwrap_or_default()
    }
}

/// Send one unary call as the client's logged-in browser would.
pub async fn call(client: &Client, method: &str, message: Value) -> RpcResponse {
    let body = serde_json::to_vec(&message).expect("request must serialize");
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri(format!("{PREFIX}{method}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json")
        .header("connect-protocol-version", "1")
        .header(header::ORIGIN, ORIGIN);
    let cookie = client.cookie_header();
    if !cookie.is_empty() {
        builder = builder.header(header::COOKIE, cookie);
    }
    if let Some(token) = client.cookie("lavaup_csrf") {
        builder = builder.header("x-csrf-token", token);
    }
    let response = client
        .router()
        .oneshot(builder.body(Body::from(body)).expect("request"))
        .await
        .expect("router");
    let (parts, body) = response.into_parts();
    let raw = body.collect().await.expect("body").to_bytes().to_vec();
    let message = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    RpcResponse {
        status: parts.status,
        message,
        headers: parts.headers,
        raw,
    }
}

/// A call without a CSRF header, for the protection test.
pub async fn call_without_csrf(client: &Client, method: &str, message: Value) -> RpcResponse {
    let body = serde_json::to_vec(&message).expect("request must serialize");
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri(format!("{PREFIX}{method}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json")
        .header("connect-protocol-version", "1")
        .header(header::ORIGIN, ORIGIN);
    let cookie = client.cookie_header();
    if !cookie.is_empty() {
        builder = builder.header(header::COOKIE, cookie);
    }
    let response = client
        .router()
        .oneshot(builder.body(Body::from(body)).expect("request"))
        .await
        .expect("router");
    let (parts, body) = response.into_parts();
    let raw = body.collect().await.expect("body").to_bytes().to_vec();
    RpcResponse {
        status: parts.status,
        message: serde_json::from_slice(&raw).unwrap_or(Value::Null),
        headers: parts.headers,
        raw,
    }
}

fn snake_to_camel(field: &str) -> String {
    let mut result = String::with_capacity(field.len());
    let mut upper = false;
    for character in field.chars() {
        if character == '_' {
            upper = true;
        } else if upper {
            result.extend(character.to_uppercase());
            upper = false;
        } else {
            result.push(character);
        }
    }
    result
}

/// Proto JSON encodes `uint64` as a string; other JSON codecs use a number.
pub fn sequence(message: &Value) -> u64 {
    message["sequence"]
        .as_u64()
        .or_else(|| {
            message["sequence"]
                .as_str()
                .and_then(|value| value.parse().ok())
        })
        .unwrap_or(0)
}

fn base64_decode(value: &str) -> Result<Vec<u8>, base64::DecodeError> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.decode(value)
}

/// Runs due jobs with the same wrapper as the real worker, including the Week
/// 23 page-sync handler.
pub async fn run_jobs(app: &TestApp) {
    // Debounce belongs to production; tests run the due job immediately.
    sqlx::query!("UPDATE ops.jobs SET run_at = clock_timestamp() WHERE status = 'queued'")
        .execute(&app.db)
        .await
        .expect("make jobs due");
    let handler = lava_up::live::LiveJobs::with_all(
        Arc::new(app.state.recurrence.clone()),
        app.state.notifications.clone(),
        Arc::new(app.state.automations.clone()),
        Arc::new(lava_up::docs::realtime::DocSyncJobs::new(
            app.db.clone(),
            app.state.docs.clone(),
        )),
    );
    lava_up::jobs::run_pending(&app.db, &handler)
        .await
        .expect("jobs");
}

/// A fresh connection id for one simulated Yjs client.
pub fn connection() -> String {
    Uuid::now_v7().to_string()
}

/// The minimal request body shared by page calls.
pub fn target(page_id: &str, connection_id: &str) -> Value {
    json!({ "page_id": page_id, "connection_id": connection_id })
}
