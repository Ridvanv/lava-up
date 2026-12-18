//! Helpers for 2FA tests: authenticator codes, enrollment and native clients.

use axum::{
    Router,
    body::Body,
    http::{Method, Request, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use totp_rs::{Builder, Secret};
use tower::ServiceExt;
use uuid::Uuid;

use super::{Client, PASSWORD, TestApp, client::TestResponse};

pub const SETUP: &str = "/api/v1/auth/two-factor/setup";
pub const ENABLE: &str = "/api/v1/auth/two-factor/enable";
pub const DISABLE: &str = "/api/v1/auth/two-factor/disable";
pub const RECOVERY_CODES: &str = "/api/v1/auth/two-factor/recovery-codes";
pub const LOGIN_TWO_FACTOR: &str = "/api/v1/auth/login/two-factor";
pub const TOKEN: &str = "/api/v1/auth/token";
pub const TOKEN_TWO_FACTOR: &str = "/api/v1/auth/token/two-factor";
pub const TOKEN_REFRESH: &str = "/api/v1/auth/token/refresh";

/// The authenticator-app code for `secret` (base32), `steps` × 30 s from now.
pub fn code(secret: &str, steps: i64) -> String {
    let totp = Builder::new()
        .with_secret(Secret::try_from_base32(secret).unwrap())
        .build()
        .unwrap();
    let time = time::OffsetDateTime::now_utc().unix_timestamp() + steps * 30;
    totp.generate(u64::try_from(time).unwrap()).to_string()
}

/// Sets up and turns on 2FA for the logged-in `client`.
/// Returns the base32 secret and the recovery codes.
pub async fn enable(client: &Client) -> (String, Vec<String>) {
    let setup = client.post(SETUP, json!({})).await;
    setup.assert_status(200);
    let secret = setup.body["secret"].as_str().unwrap().to_owned();
    let enabled = client
        .post(
            ENABLE,
            json!({ "password": PASSWORD, "code": code(&secret, 0) }),
        )
        .await;
    enabled.assert_status(200);
    let codes = enabled.body["recovery_codes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|code| code.as_str().unwrap().to_owned())
        .collect();
    (secret, codes)
}

/// Logs `dev@example.com` in with the password and returns the 2FA challenge token.
pub async fn challenge(client: &Client) -> String {
    let login = client.login("dev@example.com", PASSWORD).await;
    login.assert_status(200);
    assert_eq!(login.body["status"], "two_factor_required");
    assert!(login.body["expires_at"].is_string());
    login.body["challenge_token"].as_str().unwrap().to_owned()
}

/// Second-step body: the challenge plus `factor` (`{"code": ...}` or `{"recovery_code": ...}`).
pub fn second_step(challenge: &str, factor: Value) -> Value {
    let Value::Object(factor) = factor else {
        panic!("factor must be a JSON object");
    };
    let mut body = json!({ "challenge_token": challenge });
    body.as_object_mut().unwrap().extend(factor);
    body
}

impl TestApp {
    /// A code is accepted only once per 30-second step; tests that log in several
    /// times within one step clear the memory of used steps.
    pub async fn forget_used_codes(&self, user_id: Uuid) {
        sqlx::query!(
            "UPDATE auth.user_two_factor SET last_used_step = NULL WHERE user_id = $1",
            user_id
        )
        .execute(&self.db)
        .await
        .unwrap();
    }

    /// A client that sends `Authorization: Bearer` and never cookies, like the desktop app.
    pub fn native(&self) -> NativeClient {
        NativeClient {
            router: lava_up::http::router(self.state.clone()),
        }
    }
}

pub struct NativeClient {
    router: Router,
}

impl NativeClient {
    pub async fn post(&self, path: &str, body: Value, token: Option<&str>) -> TestResponse {
        let authorization = token.map(|token| format!("Bearer {token}"));
        self.send(Method::POST, path, Some(body), authorization)
            .await
    }

    pub async fn get(&self, path: &str, token: &str) -> TestResponse {
        self.send(Method::GET, path, None, Some(format!("Bearer {token}")))
            .await
    }

    /// GET with a raw `Authorization` header value, e.g. a malformed one.
    pub async fn get_with_authorization(&self, path: &str, authorization: &str) -> TestResponse {
        self.send(Method::GET, path, None, Some(authorization.to_owned()))
            .await
    }

    /// Logs in without 2FA and returns the token response body.
    pub async fn login(&self, email: &str) -> Value {
        let response = self
            .post(TOKEN, json!({ "email": email, "password": PASSWORD }), None)
            .await;
        response.assert_status(200);
        assert_eq!(response.body["status"], "authenticated");
        response.body
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        authorization: Option<String>,
    ) -> TestResponse {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(authorization) = authorization {
            request = request.header(header::AUTHORIZATION, authorization);
        }
        let request = match body {
            Some(json) => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json.to_string())),
            None => request.body(Body::empty()),
        }
        .unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        TestResponse {
            status: parts.status.as_u16(),
            headers: parts.headers,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            raw: bytes.to_vec(),
        }
    }
}
