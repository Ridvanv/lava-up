//! Files of doc pages: uploading and deleting. Reading them goes through the
//! attachments service, which checks the page's visibility.

use uuid::Uuid;

use super::{DocService, page_state::lock_live_page};
use crate::{
    error::{AppError, AppResult},
    tasks::attachments::{
        model::Attachment,
        repository as files_rows,
        service::{PageFileOwner, Upload},
    },
    workspaces::model::Viewer,
};

impl DocService {
    /// Attaches a file to a live page. Anyone who may see the doc may attach. The
    /// file is stored first, then recorded under the page's locks; if recording
    /// fails the contents are removed again.
    pub async fn upload_page_file(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        upload: Upload,
    ) -> AppResult<Attachment> {
        let page = self.get_page(viewer, page_id).await?;
        let owner = PageFileOwner {
            workspace_id: page.workspace_id,
            page_id,
            uploader: viewer.user_id,
        };
        let stored = self.attachments.store_page_file(&owner, &upload).await?;
        let recorded = self
            .record_page_file(viewer, &owner, &stored, &upload)
            .await;
        if recorded.is_err() {
            self.attachments.remove_contents(&stored.key).await;
        }
        recorded
    }

    /// Deletes a page's file. Only its uploader may (`403` otherwise), and only
    /// while the page is live.
    pub async fn delete_page_file(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        attachment_id: Uuid,
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        lock_live_page(self, &mut transaction, viewer, page_id).await?;
        let attachment = files_rows::find(&mut *transaction, attachment_id)
            .await?
            .filter(|attachment| attachment.page_id == Some(page_id))
            .ok_or(AppError::NotFound)?;
        if attachment.uploaded_by != Some(viewer.user_id) {
            return Err(AppError::Forbidden);
        }
        files_rows::delete(&mut *transaction, attachment_id).await?;
        transaction.commit().await?;
        self.attachments
            .remove_contents(&attachment.object_key)
            .await;
        Ok(())
    }

    async fn record_page_file(
        &self,
        viewer: Viewer,
        owner: &PageFileOwner,
        stored: &crate::tasks::attachments::service::StoredPageFile,
        upload: &Upload,
    ) -> AppResult<Attachment> {
        let mut transaction = self.db.begin().await?;
        lock_live_page(self, &mut transaction, viewer, owner.page_id).await?;
        let attachment = self
            .attachments
            .record_page_file(&mut transaction, owner, stored, upload)
            .await?;
        transaction.commit().await?;
        Ok(attachment)
    }
}
