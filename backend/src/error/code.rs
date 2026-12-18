//! The stable error codes of the API.

use serde::Serialize;
use utoipa::ToSchema;

/// Machine-readable error code of every error response. Part of the API
/// contract: values are never renamed or removed within v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// Malformed request (bad JSON, unknown field, invalid query string).
    BadRequest,
    /// The body is not JSON.
    UnsupportedMediaType,
    /// An uploaded file is larger than the limit; see `message`.
    PayloadTooLarge,
    /// One or more fields are invalid; see `fields`.
    ValidationError,
    /// Not logged in, or the session expired.
    Unauthenticated,
    InvalidCredentials,
    CsrfFailed,
    /// Logged in, but not allowed to do this.
    Forbidden,
    NotFound,
    /// The request conflicts with the current state; see `message`.
    Conflict,
    /// A save named an old version. `fields.current_version` has the version now.
    StaleVersion,
    /// An emailed link token is invalid or expired.
    InvalidToken,
    InvalidTwoFactorCode,
    LoginChallengeExpired,
    TooManyRequests,
    ServiceUnavailable,
    InternalError,
}

#[cfg(test)]
mod tests {
    use super::ErrorCode;

    #[test]
    fn codes_serialize_in_snake_case() {
        let serialized = serde_json::to_value(ErrorCode::InvalidTwoFactorCode).ok();
        assert_eq!(serialized, Some("invalid_two_factor_code".into()));
    }
}
