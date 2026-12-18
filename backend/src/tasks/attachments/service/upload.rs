//! Uploading and deleting files.

use axum::body::Bytes;
use serde_json::json;
use uuid::Uuid;

use super::{
    AttachmentService,
    access::{authorize, target_ids},
    remove_objects,
};
use crate::{
    error::{AppError, AppResult},
    tasks::{
        attachments::{
            model::{Attachment, MAX_ATTACHMENTS_PER_TASK, object_key},
            repository::{self, NewAttachment},
            values::{FileName, detect_content_type, sha256_hex},
        },
        model::{ActivityKind, NewActivity},
        repository::activity,
        service::{TaskEditor, ensure_active, lock_task},
    },
};

/// Where a file goes.
#[derive(Debug, Clone, Copy)]
pub enum UploadTarget {
    Task(Uuid),
    Comment(Uuid),
}

pub struct Upload {
    pub filename: FileName,
    pub content: Bytes,
}

/// A stored object waiting for its row.
struct Stored<'a> {
    task_id: Uuid,
    comment_id: Option<Uuid>,
    id: Uuid,
    key: &'a str,
    content_type: &'static str,
}

impl AttachmentService {
    /// Stores the file, then records it. The object is written first so a
    /// row never points at nothing; if recording fails it is deleted again.
    pub async fn upload(
        &self,
        editor: TaskEditor,
        target: UploadTarget,
        upload: Upload,
    ) -> AppResult<Attachment> {
        if upload.content.is_empty() {
            return Err(AppError::field("file", "must not be empty"));
        }
        // Checked before storing anything; checked again under the lock.
        let (task_id, comment_id) = self.resolve(editor, target).await?;
        let task = self.tasks.get(editor.viewer, task_id).await?;
        let id = Uuid::now_v7();
        let key = object_key(task.workspace_id, id);
        let content_type = detect_content_type(&upload.content);
        self.files
            .put(&key, upload.content.clone(), content_type)
            .await?;
        let stored = Stored {
            task_id,
            comment_id,
            id,
            key: &key,
            content_type,
        };
        let recorded = self.record(editor, &stored, &upload).await;
        if recorded.is_err() {
            remove_objects(&*self.files, &[key]).await;
        }
        recorded
    }

    /// The uploader or a holder of `tasks.manage` deletes a file for good.
    pub async fn delete(&self, editor: TaskEditor, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let attachment = repository::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let task_id = attachment
            .task_id
            .ok_or_else(|| AppError::conflict("A doc page's file is deleted through its page."))?;
        let task = lock_task(&mut transaction, editor.viewer, task_id).await?;
        ensure_active(&task)?;
        if !editor.manages_tasks && attachment.uploaded_by != Some(editor.viewer.user_id) {
            return Err(AppError::Forbidden);
        }
        repository::delete(&mut *transaction, id).await?;
        let entry = NewActivity::new(
            ActivityKind::AttachmentRemoved,
            json!({ "attachment_id": id, "filename": attachment.filename }),
        );
        activity::record(
            &mut *transaction,
            task.id,
            editor.viewer.actor_id(),
            &entry.for_actor(editor.viewer),
        )
        .await?;
        transaction.commit().await?;
        remove_objects(&*self.files, &[attachment.object_key]).await;
        Ok(())
    }

    /// The task (and comment) a file goes to, if the editor may attach there.
    async fn resolve(
        &self,
        editor: TaskEditor,
        target: UploadTarget,
    ) -> AppResult<(Uuid, Option<Uuid>)> {
        let mut connection = self.db.acquire().await?;
        let (task_id, comment_id) = target_ids(&mut connection, target).await?;
        let task = self.tasks.get(editor.viewer, task_id).await?;
        authorize(&mut connection, editor, &task, comment_id).await?;
        Ok((task_id, comment_id))
    }

    async fn record(
        &self,
        editor: TaskEditor,
        stored: &Stored<'_>,
        upload: &Upload,
    ) -> AppResult<Attachment> {
        let mut transaction = self.db.begin().await?;
        let task = lock_task(&mut transaction, editor.viewer, stored.task_id).await?;
        authorize(&mut transaction, editor, &task, stored.comment_id).await?;
        if repository::count_of_task(&mut *transaction, task.id).await? >= MAX_ATTACHMENTS_PER_TASK
        {
            return Err(AppError::conflict("A task can have at most 100 files."));
        }
        let size = i64::try_from(upload.content.len())
            .map_err(|_| AppError::field("file", "is too large"))?;
        let used = repository::lock_workspace_usage(&mut *transaction, task.workspace_id).await?;
        let quota = i64::try_from(self.limits.workspace_quota_bytes).unwrap_or(i64::MAX);
        if used.saturating_add(size) > quota {
            return Err(AppError::conflict(
                "This workspace's file storage is full. Delete files to make room.",
            ));
        }
        let checksum = sha256_hex(&upload.content);
        let id = stored.id;
        let row = NewAttachment {
            id,
            workspace_id: task.workspace_id,
            task_id: Some(task.id),
            page_id: None,
            comment_id: stored.comment_id,
            filename: upload.filename.as_str(),
            content_type: stored.content_type,
            size_bytes: size,
            checksum_sha256: &checksum,
            object_key: stored.key,
            uploaded_by: editor.viewer.user_id,
        };
        repository::insert(&mut *transaction, &row).await?;
        let entry = NewActivity::new(
            ActivityKind::AttachmentAdded,
            json!({ "attachment_id": id, "filename": row.filename, "comment_id": row.comment_id }),
        )
        .for_actor(editor.viewer);
        activity::record(&mut *transaction, task.id, editor.viewer.actor_id(), &entry).await?;
        let attachment = repository::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        transaction.commit().await?;
        tracing::info!(attachment_id = %id, task_id = %task.id, size, "file attached");
        Ok(attachment)
    }
}
