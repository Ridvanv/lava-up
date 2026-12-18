//! A file upload: the raw request body, up to the configured size.

use std::sync::Arc;

use axum::{
    body::{Bytes, to_bytes},
    extract::{FromRef, FromRequest, Request},
};
use http_body_util::LengthLimitError;

use crate::{config::Config, error::AppError};

const MEGABYTE: u64 = 1024 * 1024;

/// The whole request body as the file's contents (any `Content-Type`; it is
/// ignored, the type is detected from the bytes). Over the limit is `413`.
pub struct FileUpload(pub Bytes);

impl<S> FromRequest<S> for FileUpload
where
    Arc<Config>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let max_bytes = Arc::<Config>::from_ref(state).attachments.max_file_bytes;
        let limit = usize::try_from(max_bytes).unwrap_or(usize::MAX);
        to_bytes(request.into_body(), limit)
            .await
            .map(Self)
            .map_err(|error| {
                let too_large = std::error::Error::source(&error)
                    .is_some_and(|source| source.is::<LengthLimitError>());
                if too_large {
                    AppError::PayloadTooLarge(format!(
                        "Files can be at most {} MB.",
                        max_bytes / MEGABYTE
                    ))
                } else {
                    AppError::BadRequest("The upload could not be read.".into())
                }
            })
    }
}
