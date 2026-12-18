//! Attachment domain types.

use time::OffsetDateTime;
use uuid::Uuid;

/// Most files one task may carry (its comments' files included).
pub const MAX_ATTACHMENTS_PER_TASK: i64 = 100;

/// A file on a task or on one of its comments.
#[derive(Debug, Clone)]
pub struct Attachment {
    pub id: Uuid,
    pub workspace_id: Uuid,
    /// The task of a task's (or comment's) file; `None` for a doc page's file.
    pub task_id: Option<Uuid>,
    /// The doc page of a page's file; `None` for a task's file.
    pub page_id: Option<Uuid>,
    pub comment_id: Option<Uuid>,
    pub filename: String,
    /// Detected from the bytes.
    pub content_type: String,
    pub size_bytes: i64,
    pub checksum_sha256: String,
    pub object_key: String,
    pub uploaded_by: Option<Uuid>,
    pub uploader_name: Option<String>,
    pub created_at: OffsetDateTime,
}

/// The object key of an attachment: chosen by the backend, never by a client.
pub fn object_key(workspace_id: Uuid, attachment_id: Uuid) -> String {
    format!("attachments/{workspace_id}/{attachment_id}")
}
