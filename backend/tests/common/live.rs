//! Minimal Connect client for `Watch` streaming tests.
//!
//! The regular [`Client`] collects whole bodies, which never finish for a live
//! stream. This helper speaks just enough of the Connect JSON protocol to open
//! one stream and read framed messages one at a time.

use std::{sync::Arc, time::Duration};

use axum::{
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt as _;
use serde_json::{Value, json};
use tower::ServiceExt as _;

use super::{Client, TestApp};

pub const WATCH: &str = "/api/v1/rpc/lavaup.live.v1.LiveService/Watch";
pub const ORIGIN: &str = "http://app.test";

pub const NOTIFICATIONS: &str = "/api/v1/notifications";
pub const UNREAD_COUNT: &str = "/api/v1/notifications/unread-count";
pub const READ_ALL: &str = "/api/v1/notifications/read-all";

pub fn notification(id: impl std::fmt::Display) -> String {
    format!("/api/v1/notifications/{id}/read")
}

/// One open `Watch` call. Dropping it closes the server stream.
pub struct WatchStream {
    body: Body,
    buffer: Vec<u8>,
    pub status: StatusCode,
    pub headers: HeaderMap,
}

impl WatchStream {
    /// Reads the next data or error envelope. Fails the test if the server
    /// does not send one within a few seconds (heartbeats arrive after 30s).
    pub async fn next(&mut self) -> Value {
        if self.status != StatusCode::OK {
            let error = self.error().await;
            panic!("Watch failed before streaming: {error}");
        }
        loop {
            if let Some((flags, payload)) = self.take_frame() {
                assert_eq!(flags & 0x01, 0, "test helper does not negotiate gzip");
                if flags & 0x02 != 0 {
                    // Connect puts terminal errors in an EndStreamResponse.
                    return serde_json::from_slice(&payload).expect("invalid end-stream JSON");
                }
                return serde_json::from_slice(&payload).expect("invalid event JSON");
            }
            let frame = tokio::time::timeout(Duration::from_secs(3), self.body.frame())
                .await
                .expect("Watch stream timed out")
                .expect("Watch body failed")
                .expect("Watch stream ended before the next event");
            self.buffer
                .extend_from_slice(&frame.into_data().expect("unexpected trailers frame"));
        }
    }

    /// The plain Connect error body sent before a stream starts.
    pub async fn error(&mut self) -> Value {
        self.buffer.clear();
        while let Some(frame) = self.body.frame().await {
            if let Ok(data) = frame
                && let Ok(data) = data.into_data()
            {
                self.buffer.extend_from_slice(&data);
            }
        }
        serde_json::from_slice(&self.buffer).unwrap_or(Value::Null)
    }

    fn take_frame(&mut self) -> Option<(u8, Vec<u8>)> {
        if self.buffer.len() < 5 {
            return None;
        }
        let flags = self.buffer[0];
        let length = u32::from_be_bytes(self.buffer[1..5].try_into().unwrap()) as usize;
        if self.buffer.len() < 5 + length {
            return None;
        }
        let payload = self.buffer[5..5 + length].to_vec();
        self.buffer.drain(..5 + length);
        Some((flags, payload))
    }
}

/// Opens `Watch` with the test app's browser cookie flow.
pub async fn watch(client: &Client, cursor: &str) -> WatchStream {
    watch_with(client, cursor, ORIGIN, None, true).await
}

/// Opens `Watch` with explicit Origin, bearer token and cookie settings, so
/// auth and CSRF/Origin tests can send malformed calls.
pub async fn watch_with(
    client: &Client,
    cursor: &str,
    origin: &str,
    authorization: Option<&str>,
    cookies: bool,
) -> WatchStream {
    let request_message = serde_json::to_vec(&json!({ "cursor": cursor })).unwrap();
    let mut framed = Vec::with_capacity(5 + request_message.len());
    framed.push(0);
    framed.extend_from_slice(&(request_message.len() as u32).to_be_bytes());
    framed.extend_from_slice(&request_message);

    let mut builder = Request::builder()
        .method(Method::POST)
        .uri(WATCH)
        .header(header::CONTENT_TYPE, "application/connect+json")
        .header("connect-protocol-version", "1")
        .header(header::ORIGIN, origin);
    if cookies {
        let cookie = client.cookie_header();
        if !cookie.is_empty() {
            builder = builder.header(header::COOKIE, cookie);
        }
    }
    if let Some(authorization) = authorization {
        builder = builder.header(header::AUTHORIZATION, authorization);
    }
    let response = client
        .router()
        .oneshot(builder.body(Body::from(framed)).unwrap())
        .await
        .unwrap();
    let (parts, body) = response.into_parts();
    WatchStream {
        body,
        buffer: Vec::new(),
        status: parts.status,
        headers: parts.headers,
    }
}

/// Runs due jobs through the same wrapper the real worker uses, so recurring
/// occurrences and timer reminders produce notifications after their write.
pub async fn run_jobs(app: &TestApp) {
    let handler = lava_up::live::LiveJobs::with_automations(
        Arc::new(app.state.recurrence.clone()),
        app.state.notifications.clone(),
        Arc::new(app.state.automations.clone()),
    );
    lava_up::jobs::run_pending(&app.db, &handler).await.unwrap();
}
