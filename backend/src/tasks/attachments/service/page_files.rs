//! Steps of a doc page's file. The docs module decides who may write to the
//! page and holds its locks; these steps store the contents and record the row
//! in the caller's transaction, with the page's file limit and the workspace
//! quota checked the same way as for task files.

use sqlx::PgConnection;
use uuid::Uuid;

use super::{AttachmentService, Upload, remove_objects};
use crate::{
    error::{AppError, AppResult},
    tasks::attachments::{
        model::{Attachment, MAX_ATTACHMENTS_PER_TASK, object_key},
        repository::{self, NewAttachment},
        values::{detect_content_type, sha256_hex},
    },
};

/// The stored object of a page file, before its row is recorded.
pub struct StoredPageFile {
    pub id: Uuid,
    pub key: String,
    pub content_type: &'static str,
}

/// Where and by whom a page file is recorded.
pub struct PageFileOwner {
    pub workspace_id: Uuid,
    pub page_id: Uuid,
    pub uploader: Uuid,
}

impl AttachmentService {
    /// Writes the contents under a key the backend chooses. The caller records
    /// the row, and calls `remove_contents` if that fails.
    pub async fn store_page_file(
        &self,
        owner: &PageFileOwner,
        upload: &Upload,
    ) -> AppResult<StoredPageFile> {
        if upload.content.is_empty() {
            return Err(AppError::field("file", "must not be empty"));
        }
        let id = Uuid::now_v7();
        let key = object_key(owner.workspace_id, id);
        let content_type = detect_content_type(&upload.content);
        self.files
            .put(&key, upload.content.clone(), content_type)
            .await?;
        Ok(StoredPageFile {
            id,
            key,
            content_type,
        })
    }

    /// Records a stored page file in the caller's transaction, which holds the
    /// page's locks. `409` when the page has too many files or the workspace is full.
    pub async fn record_page_file(
        &self,
        transaction: &mut PgConnection,
        owner: &PageFileOwner,
        stored: &StoredPageFile,
        upload: &Upload,
    ) -> AppResult<Attachment> {
        if repository::count_of_page(&mut *transaction, owner.page_id).await?
            >= MAX_ATTACHMENTS_PER_TASK
        {
            return Err(AppError::conflict("A page can have at most 100 files."));
        }
        let size = i64::try_from(upload.content.len())
            .map_err(|_| AppError::field("file", "is too large"))?;
        let used = repository::lock_workspace_usage(&mut *transaction, owner.workspace_id).await?;
        let quota = i64::try_from(self.limits.workspace_quota_bytes).unwrap_or(i64::MAX);
        if used.saturating_add(size) > quota {
            return Err(AppError::conflict(
                "This workspace's file storage is full. Delete files to make room.",
            ));
        }
        let checksum = sha256_hex(&upload.content);
        let row = NewAttachment {
            id: stored.id,
            workspace_id: owner.workspace_id,
            task_id: None,
            page_id: Some(owner.page_id),
            comment_id: None,
            filename: upload.filename.as_str(),
            content_type: stored.content_type,
            size_bytes: size,
            checksum_sha256: &checksum,
            object_key: &stored.key,
            uploaded_by: owner.uploader,
        };
        repository::insert(&mut *transaction, &row).await?;
        repository::find(&mut *transaction, stored.id)
            .await?
            .ok_or(AppError::NotFound)
    }

    /// Removes stored contents, e.g. after their row could not be recorded.
    pub async fn remove_contents(&self, key: &str) {
        remove_objects(&*self.files, &[key.to_owned()]).await;
    }
}
