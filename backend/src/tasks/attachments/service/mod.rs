//! Attachment use cases.
//!
//! Files belong to a task (optionally to one of its comments), so the task
//! decides access: whoever can see the task lists and downloads its files.
//! Whoever may edit the task (managers, or its assignees) attaches files to
//! it; a comment's author attaches files to the comment. The uploader and
//! holders of `tasks.manage` delete them. Contents are stored in the
//! [`FileStore`] under keys the backend chooses; metadata is in Postgres.

mod access;
mod page_files;
mod upload;

pub use page_files::{PageFileOwner, StoredPageFile};
pub use upload::{Upload, UploadTarget};

use std::sync::Arc;

use axum::body::Bytes;
use sqlx::PgPool;
use uuid::Uuid;

use super::{model::Attachment, repository};
use crate::{
    config::AttachmentLimits,
    error::{AppError, AppResult},
    infra::storage::FileStore,
    tasks::TaskService,
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct AttachmentService {
    db: PgPool,
    tasks: TaskService,
    files: Arc<dyn FileStore>,
    limits: AttachmentLimits,
}

impl AttachmentService {
    pub fn new(
        db: PgPool,
        tasks: TaskService,
        files: Arc<dyn FileStore>,
        limits: AttachmentLimits,
    ) -> Self {
        Self {
            db,
            tasks,
            files,
            limits,
        }
    }

    /// The task's files, its comments' included, oldest first.
    pub async fn of_task(&self, viewer: Viewer, task_id: Uuid) -> AppResult<Vec<Attachment>> {
        self.tasks.get(viewer, task_id).await?;
        Ok(repository::of_task(&self.db, task_id).await?)
    }

    /// The doc page's files, oldest first. `404` if the page is not visible.
    pub async fn of_page(&self, viewer: Viewer, page_id: Uuid) -> AppResult<Vec<Attachment>> {
        self.ensure_page_visible(viewer, page_id).await?;
        Ok(repository::of_page(&self.db, page_id).await?)
    }

    /// One file's metadata. `404` if it does not exist or its task or doc page
    /// is not visible.
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Attachment> {
        let attachment = repository::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        match (attachment.task_id, attachment.page_id) {
            (Some(task_id), _) => {
                self.tasks.get(viewer, task_id).await?;
            }
            (None, Some(page_id)) => self.ensure_page_visible(viewer, page_id).await?,
            (None, None) => return Err(AppError::NotFound),
        }
        Ok(attachment)
    }

    /// `404` unless the viewer may see the doc page.
    pub(crate) async fn ensure_page_visible(&self, viewer: Viewer, page_id: Uuid) -> AppResult<()> {
        if repository::page_readable(&self.db, page_id, viewer.user_id, viewer.sees_all).await? {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// The file and its contents, after the same access check.
    pub async fn download(&self, viewer: Viewer, id: Uuid) -> AppResult<(Attachment, Bytes)> {
        let attachment = self.get(viewer, id).await?;
        let content = self
            .files
            .get(&attachment.object_key)
            .await?
            .ok_or_else(|| {
                AppError::Internal(anyhow::anyhow!("attachment {id} has no stored object"))
            })?;
        Ok((attachment, content))
    }
}

/// Deletes stored objects after their rows are gone (call after commit).
/// Best effort: a failure is logged and the object stays as an orphan for
/// the cleanup job; the deletion the user asked for has happened.
pub async fn remove_objects(files: &dyn FileStore, keys: &[String]) {
    for key in keys {
        if let Err(error) = files.delete(key).await {
            tracing::warn!(%error, %key, "stored file could not be deleted");
        }
    }
}
