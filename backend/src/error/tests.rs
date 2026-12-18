use std::time::Duration;

use axum::{
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
};
use http_body_util::BodyExt;

use super::{AppError, FieldError};

async fn render(error: AppError) -> (StatusCode, HeaderMap, String) {
    let (parts, body) = error.into_response().into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    (
        parts.status,
        parts.headers,
        String::from_utf8(bytes.to_vec()).unwrap(),
    )
}

#[tokio::test]
async fn internal_errors_do_not_leak_details() {
    let (status, _, body) = render(AppError::Internal(anyhow::anyhow!("secret detail"))).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!body.contains("secret"));
    assert!(body.contains("internal_error"));
}

#[tokio::test]
async fn validation_errors_list_fields() {
    let error = AppError::Validation(vec![FieldError {
        field: "email",
        message: "is invalid".into(),
    }]);
    let (status, _, body) = render(error).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body.contains(r#""fields":{"email":"is invalid"}"#),
        "{body}"
    );
}

#[tokio::test]
async fn rate_limit_errors_set_retry_after() {
    let error = AppError::TooManyRequests {
        retry_after: Duration::from_secs(42),
    };
    let (status, headers, _) = render(error).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(headers[header::RETRY_AFTER], "42");
}
