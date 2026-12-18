//! A tiny HTTP client over the router that behaves like a browser:
//! stores cookies from `Set-Cookie` and sends the CSRF header automatically.

mod response;

pub use response::TestResponse;

use std::{collections::BTreeMap, sync::Mutex};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

pub struct Client {
    router: Router,
    cookies: Mutex<BTreeMap<String, String>>,
}

impl Client {
    pub fn new(router: Router) -> Self {
        Self {
            router,
            cookies: Mutex::default(),
        }
    }

    /// A clone for helpers that speak a non-JSON protocol (the Connect stream).
    pub fn router(&self) -> Router {
        self.router.clone()
    }

    pub async fn get(&self, path: &str) -> TestResponse {
        self.send(Method::GET, path, None, true).await
    }

    pub async fn post(&self, path: &str, body: Value) -> TestResponse {
        self.send(Method::POST, path, json_body(&body), true).await
    }

    pub async fn put(&self, path: &str, body: Value) -> TestResponse {
        self.send(Method::PUT, path, json_body(&body), true).await
    }

    pub async fn patch(&self, path: &str, body: Value) -> TestResponse {
        self.send(Method::PATCH, path, json_body(&body), true).await
    }

    pub async fn delete(&self, path: &str) -> TestResponse {
        self.send(Method::DELETE, path, None, true).await
    }

    /// POST with raw bytes as the body (file uploads).
    pub async fn post_bytes(&self, path: &str, bytes: Vec<u8>) -> TestResponse {
        let body = Some(("application/octet-stream", bytes));
        self.send(Method::POST, path, body, true).await
    }

    /// POST without the CSRF header, to test CSRF protection.
    pub async fn post_without_csrf(&self, path: &str, body: Value) -> TestResponse {
        self.send(Method::POST, path, json_body(&body), false).await
    }

    /// GET with this client's cookies and a bearer token as well.
    pub async fn get_with_bearer(&self, path: &str, token: &str) -> TestResponse {
        self.send_full(
            Method::GET,
            path,
            None,
            true,
            Some(format!("Bearer {token}")),
        )
        .await
    }

    pub async fn login(&self, email: &str, password: &str) -> TestResponse {
        self.post(
            "/api/v1/auth/login",
            json!({ "email": email, "password": password }),
        )
        .await
    }

    /// Overwrites a cookie, e.g. to replay an old token.
    pub fn set_cookie(&self, name: &str, value: &str) {
        self.cookies
            .lock()
            .unwrap()
            .insert(name.to_owned(), value.to_owned());
    }

    pub fn cookie(&self, name: &str) -> Option<String> {
        self.cookies.lock().unwrap().get(name).cloned()
    }

    /// The current cookies as one header value, for raw protocol helpers.
    pub fn cookie_header(&self) -> String {
        self.cookies
            .lock()
            .unwrap()
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join("; ")
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<(&'static str, Vec<u8>)>,
        csrf: bool,
    ) -> TestResponse {
        self.send_full(method, path, body, csrf, None).await
    }

    async fn send_full(
        &self,
        method: Method,
        path: &str,
        body: Option<(&'static str, Vec<u8>)>,
        csrf: bool,
        authorization: Option<String>,
    ) -> TestResponse {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(authorization) = authorization {
            request = request.header(header::AUTHORIZATION, authorization);
        }
        let cookie_header = {
            let jar = self.cookies.lock().unwrap();
            jar.iter()
                .map(|(key, value)| format!("{key}={value}"))
                .collect::<Vec<_>>()
                .join("; ")
        };
        if !cookie_header.is_empty() {
            request = request.header(header::COOKIE, cookie_header);
        }
        if let (true, Some(token)) = (csrf, self.cookie("lavaup_csrf")) {
            request = request.header("x-csrf-token", token);
        }
        let request = match body {
            Some((content_type, bytes)) => request
                .header(header::CONTENT_TYPE, content_type)
                .body(Body::from(bytes)),
            None => request.body(Body::empty()),
        }
        .unwrap();

        let response = self.router.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        let response = TestResponse {
            status: parts.status.as_u16(),
            headers: parts.headers,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            raw: bytes.to_vec(),
        };
        self.store_cookies(&response);
        response
    }

    fn store_cookies(&self, response: &TestResponse) {
        let mut jar = self.cookies.lock().unwrap();
        for set_cookie in response.set_cookies() {
            let pair = set_cookie.split(';').next().unwrap_or_default();
            let Some((name, value)) = pair.split_once('=') else {
                continue;
            };
            if value.is_empty() || set_cookie.contains("Max-Age=0") {
                jar.remove(name);
            } else {
                jar.insert(name.to_owned(), value.to_owned());
            }
        }
    }
}

fn json_body(body: &Value) -> Option<(&'static str, Vec<u8>)> {
    Some(("application/json", body.to_string().into_bytes()))
}
