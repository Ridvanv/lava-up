//! Connect canonical codes mapped to the REST `ErrorCode` contract.

use connectrpc::{ConnectError, ErrorCode as ConnectCode};

use crate::error::{AppError, ErrorCode};

/// The stable REST code for each Connect code used by the live API.
pub const fn rest_code(code: ConnectCode) -> ErrorCode {
    match code {
        ConnectCode::InvalidArgument => ErrorCode::BadRequest,
        ConnectCode::Unauthenticated => ErrorCode::Unauthenticated,
        ConnectCode::PermissionDenied => ErrorCode::Forbidden,
        ConnectCode::NotFound => ErrorCode::NotFound,
        ConnectCode::ResourceExhausted => ErrorCode::TooManyRequests,
        ConnectCode::Unavailable => ErrorCode::ServiceUnavailable,
        ConnectCode::Internal => ErrorCode::InternalError,
        _ => ErrorCode::InternalError,
    }
}

/// Converts an application error into a Connect error with a canonical code.
pub fn connect_error(error: AppError) -> ConnectError {
    let (code, message) = match error {
        AppError::BadRequest(message) => (ConnectCode::InvalidArgument, message),
        AppError::Validation(_) => (
            ConnectCode::InvalidArgument,
            "the request has invalid fields".into(),
        ),
        AppError::Unauthenticated | AppError::InvalidCredentials | AppError::CsrfFailed => (
            ConnectCode::Unauthenticated,
            "authentication required".into(),
        ),
        AppError::Forbidden => (ConnectCode::PermissionDenied, "forbidden".into()),
        AppError::NotFound => (ConnectCode::NotFound, "not found".into()),
        AppError::TooManyRequests { .. } | AppError::PayloadTooLarge(_) => {
            (ConnectCode::ResourceExhausted, "limit reached".into())
        }
        AppError::ServiceUnavailable => (ConnectCode::Unavailable, "unavailable".into()),
        AppError::Conflict(message) => (ConnectCode::ResourceExhausted, message),
        other => {
            tracing::error!(error = %other, "live RPC internal error");
            (ConnectCode::Internal, "internal error".into())
        }
    };
    ConnectError::new(code, message)
}

#[cfg(test)]
mod tests {
    use connectrpc::ErrorCode;

    use super::rest_code;

    #[test]
    fn canonical_codes_match_rest_contract() {
        let json = |code| serde_json::to_value(rest_code(code)).ok();
        assert_eq!(
            json(ErrorCode::Unauthenticated),
            Some("unauthenticated".into())
        );
        assert_eq!(json(ErrorCode::PermissionDenied), Some("forbidden".into()));
    }
}
