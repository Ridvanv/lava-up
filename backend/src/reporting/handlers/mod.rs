//! Handlers only parse, call the service and map
//! results; all access rules and aggregation live below them.

pub mod board;
pub mod exports;
pub mod overviews;

use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};

use crate::{
    auth::{Authorized, require::ViewWork},
    error::{AppError, AppResult},
};

type Reader = Authorized<ViewWork>;

fn download(bytes: Vec<u8>, content_type: HeaderValue, filename: &str) -> AppResult<Response> {
    let header_value = |value: String| {
        HeaderValue::from_str(&value).map_err(|error| AppError::Internal(error.into()))
    };
    let headers = [
        (header::CONTENT_TYPE, content_type),
        (
            header::CONTENT_DISPOSITION,
            header_value(format!("attachment; filename=\"{filename}\""))?,
        ),
        (
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("default-src 'none'; sandbox"),
        ),
    ];
    Ok((StatusCode::OK, headers, bytes).into_response())
}

/// Downloads an in-memory workbook without letting it run as a page.
pub(super) fn xlsx(bytes: Vec<u8>, filename: &str) -> AppResult<Response> {
    download(
        bytes,
        HeaderValue::from_static(
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        filename,
    )
}

/// Downloads a server-rendered PDF without letting it run as a page.
pub(super) fn pdf(bytes: Vec<u8>, filename: &str) -> AppResult<Response> {
    download(bytes, HeaderValue::from_static("application/pdf"), filename)
}
