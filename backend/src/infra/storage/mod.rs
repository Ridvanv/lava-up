//! File storage (port + adapters) for attachment contents.
//!
//! Metadata lives in Postgres; the bytes live in an S3-compatible object
//! store (MinIO in development, any S3 in production), or in memory for
//! tests. Objects are only ever addressed by keys the backend builds, so a
//! client can never choose or guess where a file goes.

mod memory;
mod s3;

pub use memory::InMemoryFileStore;
pub use s3::S3FileStore;

use axum::body::Bytes;

use super::BoxFuture;
use crate::error::AppError;

/// The object store failed or could not be reached. Reported to clients as
/// `503` (the request may succeed later); the cause is logged.
#[derive(Debug, thiserror::Error)]
#[error("file storage failed: {0}")]
pub struct StorageError(pub String);

impl From<StorageError> for AppError {
    fn from(error: StorageError) -> Self {
        tracing::error!(%error, "file storage failed");
        Self::ServiceUnavailable
    }
}

/// Raw object storage. Implemented for S3 and in memory.
pub trait FileStore: Send + Sync + 'static {
    fn put<'a>(
        &'a self,
        key: &'a str,
        content: Bytes,
        content_type: &'a str,
    ) -> BoxFuture<'a, Result<(), StorageError>>;
    /// `None` if there is no object under `key`.
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<Option<Bytes>, StorageError>>;
    /// Deleting a missing object succeeds.
    fn delete<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<(), StorageError>>;
}
