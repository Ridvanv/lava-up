//! File storage (attachments) configuration.

use std::fmt;

use super::reader::Reader;

const MEGABYTE: u64 = 1024 * 1024;
const GIGABYTE: u64 = 1024 * MEGABYTE;
/// Development defaults match the `minio` service in docker-compose.yml.
const DEV_ENDPOINT: &str = "http://localhost:9000";
const DEV_ACCESS_KEY_ID: &str = "lavaup";
const DEV_SECRET_ACCESS_KEY: &str = "lavaup-development-only";

/// The S3-compatible object store for attachment contents.
#[derive(Clone)]
pub struct StorageConfig {
    /// `http(s)://host[:port]`; the bucket is addressed path-style.
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

impl fmt::Debug for StorageConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StorageConfig")
            .field("endpoint", &self.endpoint)
            .field("bucket", &self.bucket)
            .field("region", &self.region)
            .field("access_key_id", &self.access_key_id)
            .field("secret_access_key", &"<redacted>")
            .finish()
    }
}

/// Size limits for attachments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachmentLimits {
    /// Largest single file, in bytes.
    pub max_file_bytes: u64,
    /// Total size of a workspace's attachments, in bytes.
    pub workspace_quota_bytes: u64,
}

pub(super) fn load_storage<F: Fn(&str) -> Option<String>>(
    reader: &mut Reader<F>,
    production: bool,
) -> (StorageConfig, AttachmentLimits) {
    let endpoint = reader.required_in_production("STORAGE_ENDPOINT", production, DEV_ENDPOINT);
    reader.check(
        endpoint.is_empty() || endpoint.starts_with("http://") || endpoint.starts_with("https://"),
        "STORAGE_ENDPOINT must start with http:// or https://",
    );
    let bucket = reader.parse_or("STORAGE_BUCKET", "lavaup-attachments".to_owned());
    let region = reader.parse_or("STORAGE_REGION", "us-east-1".to_owned());
    let access_key_id =
        reader.required_in_production("STORAGE_ACCESS_KEY_ID", production, DEV_ACCESS_KEY_ID);
    let secret_access_key = reader.required_in_production(
        "STORAGE_SECRET_ACCESS_KEY",
        production,
        DEV_SECRET_ACCESS_KEY,
    );
    let max_file_megabytes = reader.parse_or("ATTACHMENT_MAX_MB", 25u64);
    let quota_gigabytes = reader.parse_or("ATTACHMENT_WORKSPACE_QUOTA_GB", 5u64);
    reader.check(
        (1..=500).contains(&max_file_megabytes),
        "ATTACHMENT_MAX_MB must be between 1 and 500",
    );
    reader.check(
        quota_gigabytes >= 1,
        "ATTACHMENT_WORKSPACE_QUOTA_GB must be at least 1",
    );

    let storage = StorageConfig {
        endpoint: endpoint.trim_end_matches('/').to_owned(),
        bucket,
        region,
        access_key_id,
        secret_access_key,
    };
    let limits = AttachmentLimits {
        max_file_bytes: max_file_megabytes * MEGABYTE,
        workspace_quota_bytes: quota_gigabytes * GIGABYTE,
    };
    (storage, limits)
}
