//! Creating, editing, archiving, restoring and deleting statuses
//! (`statuses.manage`).

use uuid::Uuid;

use super::{MAX_STATUSES_PER_GROUP, StatusService, lock_group, lock_status, name_conflict};
use crate::{
    db,
    error::{AppError, AppResult},
    statuses::{
        model::{Status, StatusCategory},
        repository::{self, order},
        values::{StatusColor, StatusName},
    },
    workspaces::model::Viewer,
};

pub struct CreateStatus {
    pub name: StatusName,
    pub color: StatusColor,
    pub category: StatusCategory,
    pub requires_note: bool,
}

/// `None` leaves a field unchanged. `make_default` moves the group's default
/// to this status.
pub struct UpdateStatus {
    pub name: Option<StatusName>,
    pub color: Option<StatusColor>,
    pub category: Option<StatusCategory>,
    pub requires_note: Option<bool>,
    pub make_default: bool,
}

impl StatusService {
    /// Adds a status at the end of the group's board.
    pub async fn create(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        command: CreateStatus,
    ) -> AppResult<Status> {
        let mut transaction = self.db.begin().await?;
        lock_group(&mut transaction, viewer, group_id).await?;
        if repository::count(&mut *transaction, group_id).await? >= MAX_STATUSES_PER_GROUP {
            return Err(AppError::conflict(
                "A group can have at most 50 statuses. Delete unused ones first.",
            ));
        }
        let status = repository::insert(
            &mut *transaction,
            group_id,
            command.name.as_str(),
            command.color.as_str(),
            command.category,
            Some(viewer.user_id),
            command.requires_note,
        )
        .await
        .map_err(name_conflict)?;
        transaction.commit().await?;
        self.forget(group_id).await;

        tracing::info!(status_id = %status.id, %group_id, actor_id = %viewer.user_id, "status created");
        Ok(status)
    }

    /// Edits an active status. A change that changes nothing writes nothing.
    pub async fn update(
        &self,
        viewer: Viewer,
        id: Uuid,
        command: UpdateStatus,
    ) -> AppResult<Status> {
        let mut transaction = self.db.begin().await?;
        let current = lock_status(&mut transaction, viewer, id).await?;
        if current.is_archived() {
            return Err(AppError::conflict(
                "Archived statuses cannot be changed. Restore it first.",
            ));
        }
        let name = command.name.as_ref().map(StatusName::as_str);
        let color = command.color.as_ref().map(StatusColor::as_str);
        let fields_change = name.is_some_and(|name| name != current.name)
            || color.is_some_and(|color| color != current.color)
            || command
                .category
                .is_some_and(|category| category != current.category)
            || command
                .requires_note
                .is_some_and(|requires| requires != current.requires_note);
        let default_changes = command.make_default && !current.is_default;
        if !fields_change && !default_changes {
            return Ok(current);
        }

        if fields_change {
            repository::update(
                &mut *transaction,
                id,
                name,
                color,
                command.category,
                command.requires_note,
            )
            .await
            .map_err(name_conflict)?;
        }
        if default_changes {
            order::clear_default(&mut *transaction, current.group_id).await?;
            order::set_default(&mut *transaction, id).await?;
        }
        let status = repository::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        transaction.commit().await?;
        self.forget(status.group_id).await;
        Ok(status)
    }

    /// Archived statuses cannot be given to tasks. The default cannot be
    /// archived, so a group always keeps one usable status.
    pub async fn archive(&self, viewer: Viewer, id: Uuid) -> AppResult<Status> {
        self.set_archived(viewer, id, true).await
    }

    pub async fn restore(&self, viewer: Viewer, id: Uuid) -> AppResult<Status> {
        self.set_archived(viewer, id, false).await
    }

    async fn set_archived(&self, viewer: Viewer, id: Uuid, archived: bool) -> AppResult<Status> {
        let mut transaction = self.db.begin().await?;
        let current = lock_status(&mut transaction, viewer, id).await?;
        if current.is_archived() == archived {
            return Ok(current);
        }
        if current.is_default {
            return Err(AppError::conflict(
                "The default status cannot be archived. Make another status the default first.",
            ));
        }
        repository::set_archived(&mut *transaction, id, archived).await?;
        let status = repository::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        transaction.commit().await?;
        self.forget(status.group_id).await;

        tracing::info!(status_id = %id, actor_id = %viewer.user_id, archived, "status archive state changed");
        Ok(status)
    }

    /// Deletes a status permanently. Neither the default nor a status that
    /// tasks still use (archived tasks included) can be deleted (`409`).
    pub async fn delete(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let current = lock_status(&mut transaction, viewer, id).await?;
        if current.is_default {
            return Err(AppError::conflict(
                "The default status cannot be deleted. Make another status the default first.",
            ));
        }
        repository::delete(&mut *transaction, id)
            .await
            .map_err(|error| {
                if db::is_restrict_violation(&error, repository::TASKS_FOREIGN_KEY) {
                    AppError::conflict(
                        "Tasks still use this status. Move them to another status first.",
                    )
                } else {
                    error.into()
                }
            })?;
        transaction.commit().await?;
        self.forget(current.group_id).await;

        tracing::info!(status_id = %id, actor_id = %viewer.user_id, "status deleted");
        Ok(())
    }
}
