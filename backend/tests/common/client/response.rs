//! A buffered response, with helpers for status codes, errors and cookies.

use axum::http::HeaderMap;
use serde_json::Value;

pub struct TestResponse {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Value,
    /// The body as received (downloads).
    pub raw: Vec<u8>,
}

impl TestResponse {
    #[track_caller]
    pub fn assert_status(&self, expected: u16) -> &Self {
        assert_eq!(
            self.status, expected,
            "unexpected status, body: {}",
            self.body
        );
        self
    }

    pub fn error_code(&self) -> &str {
        self.body["error"]["code"].as_str().unwrap_or_default()
    }

    pub fn set_cookies(&self) -> Vec<String> {
        self.headers
            .get_all(axum::http::header::SET_COOKIE)
            .iter()
            .map(|value| value.to_str().unwrap().to_owned())
            .collect()
    }
}
