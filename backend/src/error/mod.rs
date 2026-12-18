//! The application-wide error type.
//!
//! Every error response has the shape
//! `{"error": {"code": "...", "message": "...", "fields": {...}?}}`.
//! Internal details are logged server-side and never sent to the client.

mod code;
mod response;

#[cfg(test)]
mod tests;

use std::time::Duration;

pub use code::ErrorCode;
pub use response::{ErrorBody, ErrorResponse};

pub type AppResult<T> = Result<T, AppError>;

/// A validation problem with a single input field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    pub field: &'static str,
    pub message: String,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("bad request: {0}")]
    BadRequest(String),

    #[error("unsupported media type")]
    UnsupportedMediaType,

    /// An upload over the size limit; the message names the limit.
    #[error("payload too large: {0}")]
    PayloadTooLarge(String),

    #[error("validation failed")]
    Validation(Vec<FieldError>),

    #[error("not authenticated")]
    Unauthenticated,

    #[error("invalid credentials")]
    InvalidCredentials,

    #[error("CSRF validation failed")]
    CsrfFailed,

    #[error("forbidden")]
    Forbidden,

    #[error("not found")]
    NotFound,

    #[error("conflict: {0}")]
    Conflict(String),
    /// A save named an old version of a page; `current` is the version now.
    #[error("stale version: current is {current}")]
    StaleVersion { current: i32 },

    #[error("invalid or expired token")]
    InvalidToken,

    /// Second login step: wrong or reused code. The client may retry with the same challenge.
    #[error("invalid two-factor code")]
    InvalidTwoFactorCode,

    /// Second login step: unknown, expired or used-up challenge. The client must log in again.
    #[error("login challenge expired")]
    LoginChallengeExpired,

    #[error("too many requests")]
    TooManyRequests { retry_after: Duration },

    #[error("service unavailable")]
    ServiceUnavailable,

    #[error(transparent)]
    Database(#[from] sqlx::Error),

    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl AppError {
    /// Shorthand for a single-field validation error.
    pub fn field(field: &'static str, message: impl Into<String>) -> Self {
        Self::Validation(vec![FieldError {
            field,
            message: message.into(),
        }])
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict(message.into())
    }
}
