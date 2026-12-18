//! S3-compatible file store: requests are signed by `rusty-s3` (sans-IO)
//! and sent with `reqwest`. Works with AWS S3 and MinIO (path-style URLs).

use std::time::Duration;

use axum::body::Bytes;
use reqwest::{Client, StatusCode, Url, header};
use rusty_s3::{Bucket, Credentials, S3Action, UrlStyle};

use super::{FileStore, StorageError};
use crate::{config::StorageConfig, infra::BoxFuture};

/// Signed URLs are used at once; a short validity limits any leak in logs.
const SIGNATURE_TTL: Duration = Duration::from_secs(60);
/// Whole request, upload included (files are at most a few dozen MB).
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

pub struct S3FileStore {
    bucket: Bucket,
    credentials: Credentials,
    client: Client,
}

impl S3FileStore {
    pub fn new(config: &StorageConfig) -> anyhow::Result<Self> {
        let endpoint: Url = config.endpoint.parse()?;
        let bucket = Bucket::new(
            endpoint,
            UrlStyle::Path,
            config.bucket.clone(),
            config.region.clone(),
        )?;
        let credentials = Credentials::new(
            config.access_key_id.clone(),
            config.secret_access_key.clone(),
        );
        let client = Client::builder().timeout(REQUEST_TIMEOUT).build()?;
        Ok(Self {
            bucket,
            credentials,
            client,
        })
    }
}

impl S3FileStore {
    /// Creates the bucket if it does not exist yet. Development only: in
    /// production the bucket and its permissions are set up by the operator.
    pub async fn ensure_bucket(&self) -> Result<(), StorageError> {
        let head = self
            .bucket
            .head_bucket(Some(&self.credentials))
            .sign(SIGNATURE_TTL);
        let response = self
            .client
            .head(head)
            .send()
            .await
            .map_err(|error| failure("head bucket", error))?;
        match response.status() {
            status if status.is_success() => Ok(()),
            StatusCode::NOT_FOUND => {
                let create = self
                    .bucket
                    .create_bucket(&self.credentials)
                    .sign(SIGNATURE_TTL);
                let response = self
                    .client
                    .put(create)
                    .send()
                    .await
                    .map_err(|error| failure("create bucket", error))?;
                if response.status().is_success() {
                    tracing::info!(bucket = self.bucket.name(), "file storage bucket created");
                    Ok(())
                } else {
                    Err(failure("create bucket", response.status()))
                }
            }
            status => Err(failure("head bucket", status)),
        }
    }
}

/// Turns a transport error or an unexpected status into a [`StorageError`].
fn failure(action: &str, detail: impl std::fmt::Display) -> StorageError {
    StorageError(format!("{action}: {detail}"))
}

impl FileStore for S3FileStore {
    fn put<'a>(
        &'a self,
        key: &'a str,
        content: Bytes,
        content_type: &'a str,
    ) -> BoxFuture<'a, Result<(), StorageError>> {
        let url = self
            .bucket
            .put_object(Some(&self.credentials), key)
            .sign(SIGNATURE_TTL);
        Box::pin(async move {
            let response = self
                .client
                .put(url)
                .header(header::CONTENT_TYPE, content_type)
                .body(content)
                .send()
                .await
                .map_err(|error| failure("put", error))?;
            if !response.status().is_success() {
                return Err(failure("put", response.status()));
            }
            Ok(())
        })
    }

    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<Option<Bytes>, StorageError>> {
        let url = self
            .bucket
            .get_object(Some(&self.credentials), key)
            .sign(SIGNATURE_TTL);
        Box::pin(async move {
            let response = self
                .client
                .get(url)
                .send()
                .await
                .map_err(|error| failure("get", error))?;
            match response.status() {
                StatusCode::NOT_FOUND => Ok(None),
                status if status.is_success() => {
                    let body = response
                        .bytes()
                        .await
                        .map_err(|error| failure("get", error))?;
                    Ok(Some(body))
                }
                status => Err(failure("get", status)),
            }
        })
    }

    fn delete<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<(), StorageError>> {
        let url = self
            .bucket
            .delete_object(Some(&self.credentials), key)
            .sign(SIGNATURE_TTL);
        Box::pin(async move {
            let response = self
                .client
                .delete(url)
                .send()
                .await
                .map_err(|error| failure("delete", error))?;
            let status = response.status();
            if status.is_success() || status == StatusCode::NOT_FOUND {
                Ok(())
            } else {
                Err(failure("delete", status))
            }
        })
    }
}
