//! A local stand-in for the Google OAuth2 token endpoint and FCM HTTP v1.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use axum::{Json, Router, body::Bytes, http::StatusCode, http::Uri, response::IntoResponse};
use lava_up::integrations::fcm::{FcmProvider, ServiceAccount};
use serde_json::{Value, json};

const TEST_KEY: &str = include_str!("../fixtures/fcm_test_only_key.pem");

#[derive(Default)]
pub struct MockFcm {
    pub token_requests: AtomicUsize,
    pub sent_to: Mutex<Vec<String>>,
}

/// Tokens named `gone-*` are unregistered (404), `bad-*` are rejected (500),
/// every other token is accepted.
pub async fn start_mock() -> (String, Arc<MockFcm>) {
    let mock = Arc::new(MockFcm::default());
    let state = mock.clone();
    let app = Router::new().fallback(move |uri: Uri, body: Bytes| {
        let mock = state.clone();
        async move { respond(&mock, &uri, &body).into_response() }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{address}"), mock)
}

fn respond(mock: &MockFcm, uri: &Uri, body: &[u8]) -> (StatusCode, Json<Value>) {
    if uri.path() == "/token" {
        mock.token_requests.fetch_add(1, Ordering::SeqCst);
        return (
            StatusCode::OK,
            Json(json!({"access_token": "mock-access", "expires_in": 3600})),
        );
    }
    let request: Value = serde_json::from_slice(body).unwrap();
    let token = request["message"]["token"].as_str().unwrap().to_owned();
    assert!(
        request["message"].get("notification").is_none(),
        "payload must be data-only"
    );
    assert!(request["message"]["data"]["notification_id"].is_string());
    mock.sent_to.lock().unwrap().push(token.clone());
    if token.starts_with("gone-") {
        let error = json!({"error": {"code": 404, "status": "NOT_FOUND",
            "details": [{"@type": "type.googleapis.com/google.firebase.fcm.v1.FcmError", "errorCode": "UNREGISTERED"}]}});
        return (StatusCode::NOT_FOUND, Json(error));
    }
    if token.starts_with("bad-") {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": {"code": 500}})),
        );
    }
    (
        StatusCode::OK,
        Json(json!({"name": "projects/demo/messages/1"})),
    )
}

pub fn provider(base: &str) -> Arc<FcmProvider> {
    // main installs the provider for the app; tests install it themselves.
    rustls::crypto::ring::default_provider()
        .install_default()
        .ok();
    let account = ServiceAccount {
        client_email: "push@demo.iam.gserviceaccount.com".into(),
        private_key: TEST_KEY.into(),
        token_uri: format!("{base}/token"),
        project_id: Some("demo".into()),
    };
    Arc::new(FcmProvider::new(account, "demo".into(), base).unwrap())
}
