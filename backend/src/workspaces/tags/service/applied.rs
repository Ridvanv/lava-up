//! Tags on the workspace itself (`workspaces.manage`).

use uuid::Uuid;

use super::{TagService, lock_workspace, tag_of_workspace};
use crate::{
    error::{AppError, AppResult},
    workspaces::{
        model::Viewer,
        tags::{model::MAX_TAGS_PER_ITEM, repository::applied},
    },
};

impl TagService {
    /// Puts one of the workspace's own tags on it. No-op if already there.
    pub async fn tag_workspace(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        tag_id: Uuid,
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        lock_workspace(&mut transaction, viewer, workspace_id).await?;
        tag_of_workspace(&mut transaction, workspace_id, tag_id).await?;
        if !applied::add(
            &mut *transaction,
            workspace_id,
            tag_id,
            Some(viewer.user_id),
        )
        .await?
        {
            return Ok(());
        }
        if applied::count(&mut *transaction, workspace_id).await? > MAX_TAGS_PER_ITEM {
            return Err(AppError::conflict("A workspace can carry at most 20 tags."));
        }
        transaction.commit().await?;
        Ok(())
    }

    /// Takes a tag off the workspace. `404` if it was not on it.
    pub async fn untag_workspace(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        tag_id: Uuid,
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        lock_workspace(&mut transaction, viewer, workspace_id).await?;
        if !applied::remove(&mut *transaction, workspace_id, tag_id).await? {
            return Err(AppError::NotFound);
        }
        transaction.commit().await?;
        Ok(())
    }
}
