//! Tags on a group (`groups.manage`). Only tags from the group's workspace.

use uuid::Uuid;

use super::{GroupService, lock};
use crate::{
    db,
    error::{AppError, AppResult},
    groups::repository::tags::{self, SAME_WORKSPACE_FOREIGN_KEY},
    workspaces::{
        model::Viewer,
        tags::{model::MAX_TAGS_PER_ITEM, service::tag_of_workspace},
    },
};

impl GroupService {
    /// Puts a tag of the group's workspace on the group. No-op if already
    /// there. `404` for a tag of another workspace.
    pub async fn add_tag(&self, viewer: Viewer, id: Uuid, tag_id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let locked = lock(&mut transaction, viewer, id).await?;
        locked.ensure_changeable()?;
        let workspace_id = locked.group.workspace_id;
        tag_of_workspace(&mut transaction, workspace_id, tag_id).await?;
        // The foreign key also covers a tag deleted in the meantime.
        let added = tags::add(
            &mut *transaction,
            id,
            workspace_id,
            tag_id,
            Some(viewer.user_id),
        )
        .await
        .map_err(|error| {
            if db::is_foreign_key_violation(&error, SAME_WORKSPACE_FOREIGN_KEY) {
                AppError::NotFound
            } else {
                error.into()
            }
        })?;
        if !added {
            return Ok(());
        }
        if tags::count(&mut *transaction, id).await? > MAX_TAGS_PER_ITEM {
            return Err(AppError::conflict("A group can carry at most 20 tags."));
        }
        transaction.commit().await?;
        Ok(())
    }

    /// Takes a tag off the group. `404` if it was not on it.
    pub async fn remove_tag(&self, viewer: Viewer, id: Uuid, tag_id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let locked = lock(&mut transaction, viewer, id).await?;
        locked.ensure_changeable()?;
        if !tags::remove(&mut *transaction, id, tag_id).await? {
            return Err(AppError::NotFound);
        }
        transaction.commit().await?;
        Ok(())
    }
}
