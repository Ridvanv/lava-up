//! Query parameters and response bodies for attachments.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{model::Attachment, values::FileName};
use crate::{
    error::{AppError, AppResult},
    tasks::comments::dto::UserLabelResponse,
};

/// The upload's file name; the body is the file itself.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct UploadQuery {
    /// 1 to 255 characters, no `/` or `\`, e.g. `report.pdf`.
    pub filename: String,
}

impl UploadQuery {
    pub fn into_filename(self) -> AppResult<FileName> {
        FileName::parse(&self.filename).map_err(|message| AppError::field("filename", message))
    }
}

#[derive(Serialize, ToSchema)]
pub struct AttachmentResponse {
    pub id: Uuid,
    /// The task the file is on; `null` for a doc page's file.
    pub task_id: Option<Uuid>,
    /// The doc page the file is on; `null` for a task's file.
    pub page_id: Option<Uuid>,
    /// Set for a comment's file.
    pub comment_id: Option<Uuid>,
    pub filename: String,
    /// Detected from the file's bytes, not taken from the upload.
    #[schema(example = "application/pdf")]
    pub content_type: String,
    pub size_bytes: i64,
    /// Lowercase hex SHA-256 of the contents.
    pub checksum_sha256: String,
    /// `null` only if the uploader's account is gone.
    pub uploaded_by: Option<UserLabelResponse>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<Attachment> for AttachmentResponse {
    fn from(attachment: Attachment) -> Self {
        let uploaded_by =
            attachment
                .uploaded_by
                .zip(attachment.uploader_name)
                .map(|(user_id, display_name)| UserLabelResponse {
                    user_id,
                    display_name,
                });
        Self {
            id: attachment.id,
            task_id: attachment.task_id,
            page_id: attachment.page_id,
            comment_id: attachment.comment_id,
            filename: attachment.filename,
            content_type: attachment.content_type,
            size_bytes: attachment.size_bytes,
            checksum_sha256: attachment.checksum_sha256,
            uploaded_by,
            created_at: attachment.created_at,
        }
    }
}

/// `Content-Disposition` for a download: always `attachment` (never shown
/// inline), with an ASCII fallback name and the exact name RFC 5987-encoded.
pub fn content_disposition(filename: &str) -> String {
    let fallback: String = filename
        .chars()
        .map(|character| match character {
            ' '..='~' if !matches!(character, '"' | '\\' | ';' | '%') => character,
            _ => '_',
        })
        .collect();
    let encoded: String = filename
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'-' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect();
    format!("attachment; filename=\"{fallback}\"; filename*=UTF-8''{encoded}")
}

#[cfg(test)]
mod tests {
    use super::content_disposition;

    #[test]
    fn download_names_are_safe_in_the_header() {
        assert_eq!(
            content_disposition("report v2.pdf"),
            "attachment; filename=\"report v2.pdf\"; filename*=UTF-8''report%20v2.pdf"
        );
        assert_eq!(
            content_disposition("a\"b;Ü.txt"),
            "attachment; filename=\"a_b__.txt\"; filename*=UTF-8''a%22b%3B%C3%9C.txt"
        );
    }
}
