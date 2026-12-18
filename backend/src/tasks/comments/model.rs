//! Comment domain types.

use serde::Deserialize;
use sqlx::types::Json;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    auth::{AuthSession, Permission},
    workspaces::model::Viewer,
};

/// A comment on a task, with its author's name and its mentions.
#[derive(Debug, Clone)]
pub struct Comment {
    pub id: Uuid,
    pub task_id: Uuid,
    /// `None` only if the author's account is gone.
    pub author_id: Option<Uuid>,
    pub author_name: Option<String>,
    /// Markdown; mentions are `<@user-id>`.
    pub body: String,
    /// Users mentioned who could see the task, alphabetical.
    pub mentions: Json<Vec<MentionLabel>>,
    /// Files attached to the comment, oldest first.
    pub attachments: Json<Vec<FileLabel>>,
    pub created_at: OffsetDateTime,
    pub edited_at: Option<OffsetDateTime>,
}

/// A mentioned user, built by SQL with the comment.
#[derive(Debug, Clone, Deserialize)]
pub struct MentionLabel {
    pub user_id: Uuid,
    pub display_name: String,
}

/// A file of a comment, built by SQL with the comment (download it with
/// `GET /attachments/{id}/content`).
#[derive(Debug, Clone, Deserialize)]
pub struct FileLabel {
    pub id: Uuid,
    pub filename: String,
    pub content_type: String,
    pub size_bytes: i64,
}

/// Who is writing, and whether they may delete anyone's comments.
#[derive(Debug, Clone, Copy)]
pub struct Commenter {
    pub viewer: Viewer,
    pub moderates: bool,
}

impl Commenter {
    pub fn of(session: &AuthSession) -> Self {
        Self {
            viewer: Viewer::of(session),
            moderates: session.has_permission(Permission::CommentsModerate),
        }
    }
}
