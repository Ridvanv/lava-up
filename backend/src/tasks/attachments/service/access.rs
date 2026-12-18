//! Who may attach files where.

use sqlx::PgConnection;
use uuid::Uuid;

use super::UploadTarget;
use crate::{
    error::{AppError, AppResult},
    tasks::{
        comments::repository as comments,
        model::Task,
        service::{TaskEditor, ensure_active},
    },
};

/// The task (and comment) of an upload target. `404` for an unknown comment.
pub(super) async fn target_ids(
    connection: &mut PgConnection,
    target: UploadTarget,
) -> AppResult<(Uuid, Option<Uuid>)> {
    match target {
        UploadTarget::Task(task_id) => Ok((task_id, None)),
        UploadTarget::Comment(comment_id) => {
            let comment = comments::find(connection, comment_id)
                .await?
                .ok_or(AppError::NotFound)?;
            Ok((comment.task_id, Some(comment_id)))
        }
    }
}

/// Task files need edit rights on the task; comment files need to be the
/// comment's author. The task must be active either way.
pub(super) async fn authorize(
    connection: &mut PgConnection,
    editor: TaskEditor,
    task: &Task,
    comment_id: Option<Uuid>,
) -> AppResult<()> {
    ensure_active(task)?;
    match comment_id {
        None => editor.ensure_may_edit(task),
        Some(comment_id) => {
            let comment = comments::find(connection, comment_id)
                .await?
                .ok_or(AppError::NotFound)?;
            if comment.author_id == Some(editor.viewer.user_id) {
                Ok(())
            } else {
                Err(AppError::Forbidden)
            }
        }
    }
}
