//! Request and response bodies for comments.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{model::Comment, values::CommentBody};
use crate::error::{AppError, AppResult};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CommentRequest {
    /// Markdown, 1 to 10,000 characters. Mention someone with `<@user-id>`;
    /// only users who can see the task are recorded as mentioned.
    #[schema(example = "Looks good, <@0193a1e2-0000-7000-8000-000000000001> can you review?")]
    pub body: String,
}

impl CommentRequest {
    pub fn into_body(self) -> AppResult<CommentBody> {
        CommentBody::parse(&self.body).map_err(|message| AppError::field("body", message))
    }
}

#[derive(Serialize, ToSchema)]
pub struct CommentResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    /// `null` only if the author's account is gone.
    pub author: Option<UserLabelResponse>,
    pub body: String,
    /// Mentioned users who can see the task, alphabetical.
    pub mentions: Vec<UserLabelResponse>,
    /// Files attached to the comment, oldest first.
    pub attachments: Vec<CommentFileResponse>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Set once the author edited the comment.
    #[serde(with = "time::serde::rfc3339::option")]
    pub edited_at: Option<OffsetDateTime>,
}

/// A file of a comment; download it with `GET /attachments/{id}/content`.
#[derive(Serialize, ToSchema)]
pub struct CommentFileResponse {
    pub id: Uuid,
    pub filename: String,
    pub content_type: String,
    pub size_bytes: i64,
}

#[derive(Serialize, ToSchema)]
pub struct UserLabelResponse {
    pub user_id: Uuid,
    pub display_name: String,
}

impl From<Comment> for CommentResponse {
    fn from(comment: Comment) -> Self {
        let author = comment
            .author_id
            .zip(comment.author_name)
            .map(|(user_id, display_name)| UserLabelResponse {
                user_id,
                display_name,
            });
        Self {
            id: comment.id,
            task_id: comment.task_id,
            author,
            body: comment.body,
            mentions: comment
                .mentions
                .0
                .into_iter()
                .map(|mention| UserLabelResponse {
                    user_id: mention.user_id,
                    display_name: mention.display_name,
                })
                .collect(),
            attachments: comment
                .attachments
                .0
                .into_iter()
                .map(|file| CommentFileResponse {
                    id: file.id,
                    filename: file.filename,
                    content_type: file.content_type,
                    size_bytes: file.size_bytes,
                })
                .collect(),
            created_at: comment.created_at,
            edited_at: comment.edited_at,
        }
    }
}
