//! Mapping `AppError` to HTTP responses.

use std::collections::BTreeMap;

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

use super::{AppError, ErrorCode};

/// JSON body of every error response.
#[derive(Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    /// Stable machine-readable code, e.g. `invalid_credentials`.
    pub code: ErrorCode,
    /// Human-readable message, safe to show to users.
    pub message: String,
    /// Per-field messages, present for `validation_error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<BTreeMap<&'static str, String>>,
}

impl AppError {
    fn status_and_code(&self) -> (StatusCode, ErrorCode) {
        match self {
            Self::BadRequest(_) => (StatusCode::BAD_REQUEST, ErrorCode::BadRequest),
            Self::UnsupportedMediaType => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                ErrorCode::UnsupportedMediaType,
            ),
            Self::PayloadTooLarge(_) => (StatusCode::PAYLOAD_TOO_LARGE, ErrorCode::PayloadTooLarge),
            Self::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, ErrorCode::ValidationError),
            Self::Unauthenticated => (StatusCode::UNAUTHORIZED, ErrorCode::Unauthenticated),
            Self::InvalidCredentials => (StatusCode::UNAUTHORIZED, ErrorCode::InvalidCredentials),
            Self::CsrfFailed => (StatusCode::FORBIDDEN, ErrorCode::CsrfFailed),
            Self::Forbidden => (StatusCode::FORBIDDEN, ErrorCode::Forbidden),
            Self::NotFound => (StatusCode::NOT_FOUND, ErrorCode::NotFound),
            Self::Conflict(_) => (StatusCode::CONFLICT, ErrorCode::Conflict),
            Self::StaleVersion { .. } => (StatusCode::CONFLICT, ErrorCode::StaleVersion),
            Self::InvalidToken => (StatusCode::BAD_REQUEST, ErrorCode::InvalidToken),
            Self::InvalidTwoFactorCode => {
                (StatusCode::UNAUTHORIZED, ErrorCode::InvalidTwoFactorCode)
            }
            Self::LoginChallengeExpired => {
                (StatusCode::UNAUTHORIZED, ErrorCode::LoginChallengeExpired)
            }
            Self::TooManyRequests { .. } => {
                (StatusCode::TOO_MANY_REQUESTS, ErrorCode::TooManyRequests)
            }
            Self::ServiceUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                ErrorCode::ServiceUnavailable,
            ),
            Self::Database(_) | Self::Internal(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, ErrorCode::InternalError)
            }
        }
    }

    /// The message shown to clients. Server-side errors get a generic message.
    fn public_message(&self) -> String {
        let message = match self {
            Self::BadRequest(message) | Self::PayloadTooLarge(message) => return message.clone(),
            Self::Conflict(message) => message,
            Self::StaleVersion { .. } => {
                "The page changed since you loaded it. Reload it and apply your change again."
            }
            Self::UnsupportedMediaType => "Expected a JSON body (Content-Type: application/json).",
            Self::Validation(_) => "Some fields are invalid.",
            Self::Unauthenticated => "You need to log in.",
            Self::InvalidCredentials => {
                "Invalid email or password, or the account is temporarily locked."
            }
            Self::CsrfFailed => "Missing or invalid CSRF token.",
            Self::Forbidden => "You do not have permission to do this.",
            Self::NotFound => "The requested resource was not found.",
            Self::InvalidToken => "This link is invalid or has expired.",
            Self::InvalidTwoFactorCode => "The code is incorrect or was already used.",
            Self::LoginChallengeExpired => "This login attempt has expired. Log in again.",
            Self::TooManyRequests { .. } => "Too many attempts. Please try again later.",
            Self::ServiceUnavailable => "The service is temporarily unavailable.",
            Self::Database(_) | Self::Internal(_) => "An internal error occurred.",
        };
        message.into()
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = self.status_and_code();
        if status.is_server_error() {
            tracing::error!(error = ?self, "request failed");
        }

        let fields = match &self {
            Self::Validation(errors) => Some(
                errors
                    .iter()
                    .map(|field_error| (field_error.field, field_error.message.clone()))
                    .collect(),
            ),
            Self::StaleVersion { current } => Some(
                [("current_version", current.to_string())]
                    .into_iter()
                    .collect(),
            ),
            _ => None,
        };
        let body = ErrorResponse {
            error: ErrorBody {
                code,
                message: self.public_message(),
                fields,
            },
        };

        let mut response = (status, Json(body)).into_response();
        if let Self::TooManyRequests { retry_after } = self {
            let seconds = retry_after.as_secs().max(1);
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}
