//! Creating, editing, archiving and restoring epics (`backlog.manage`).

use time::Date;
use uuid::Uuid;

use super::{EpicService, lock_epic, lock_group, name_conflict, reload};
use crate::{
    epics::{
        model::Epic,
        repository::{self, EpicChanges, NewEpic},
        values::{EpicColor, EpicDescription, EpicName, check_dates},
    },
    error::{AppError, AppResult},
    workspaces::model::Viewer,
};

pub struct CreateEpic {
    pub name: EpicName,
    pub description: Option<EpicDescription>,
    pub color: EpicColor,
    pub start_date: Option<Date>,
    /// Not before `start_date` (checked at the edge).
    pub target_date: Option<Date>,
}

/// `None` leaves a field unchanged; `Some(None)` clears it. The dates are
/// checked against each other after merging with the current ones.
pub struct UpdateEpic {
    pub name: Option<EpicName>,
    pub description: Option<Option<EpicDescription>>,
    pub color: Option<EpicColor>,
    pub start_date: Option<Option<Date>>,
    pub target_date: Option<Option<Date>>,
}

impl EpicService {
    pub async fn create(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        command: CreateEpic,
    ) -> AppResult<Epic> {
        let mut transaction = self.db.begin().await?;
        lock_group(&mut transaction, viewer, group_id).await?;
        let new_epic = NewEpic {
            group_id,
            name: command.name.as_str(),
            description: command.description.as_ref().map(EpicDescription::as_str),
            color: command.color.as_str(),
            start_date: command.start_date,
            target_date: command.target_date,
            created_by: viewer.user_id,
        };
        let id = repository::insert(&mut *transaction, &new_epic)
            .await
            .map_err(name_conflict)?;
        let epic = reload(&mut transaction, id).await?;
        transaction.commit().await?;

        tracing::info!(epic_id = %id, %group_id, actor_id = %viewer.user_id, "epic created");
        Ok(epic)
    }

    /// Edits an active epic. A change that changes nothing writes nothing.
    pub async fn update(&self, viewer: Viewer, id: Uuid, command: UpdateEpic) -> AppResult<Epic> {
        let mut transaction = self.db.begin().await?;
        let current = lock_epic(&mut transaction, viewer, id).await?;
        if current.is_archived() {
            return Err(AppError::conflict(
                "Archived epics cannot be changed. Restore it first.",
            ));
        }
        let changes = EpicChanges {
            name: command
                .name
                .as_ref()
                .map(EpicName::as_str)
                .filter(|name| *name != current.name),
            description: command
                .description
                .as_ref()
                .map(|description| description.as_ref().map(EpicDescription::as_str))
                .filter(|description| *description != current.description.as_deref()),
            color: command
                .color
                .as_ref()
                .map(EpicColor::as_str)
                .filter(|color| *color != current.color),
            start_date: command
                .start_date
                .filter(|date| *date != current.start_date),
            target_date: command
                .target_date
                .filter(|date| *date != current.target_date),
        };
        let start = changes.start_date.unwrap_or(current.start_date);
        let target = changes.target_date.unwrap_or(current.target_date);
        check_dates(start, target).map_err(|message| match changes.target_date {
            Some(_) => AppError::field("target_date", message),
            None => AppError::field("start_date", "must be on or before target_date"),
        })?;
        let changes_anything = changes.name.is_some()
            || changes.description.is_some()
            || changes.color.is_some()
            || changes.start_date.is_some()
            || changes.target_date.is_some();
        if !changes_anything {
            return Ok(current);
        }
        repository::update(&mut *transaction, id, &changes)
            .await
            .map_err(name_conflict)?;
        let epic = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(epic)
    }

    /// Archived epics keep their tasks but take no new ones. Archiving twice
    /// changes nothing.
    pub async fn archive(&self, viewer: Viewer, id: Uuid) -> AppResult<Epic> {
        self.set_archived(viewer, id, true).await
    }

    /// Restoring needs the name to be free among the active epics (`409`).
    pub async fn restore(&self, viewer: Viewer, id: Uuid) -> AppResult<Epic> {
        self.set_archived(viewer, id, false).await
    }

    async fn set_archived(&self, viewer: Viewer, id: Uuid, archived: bool) -> AppResult<Epic> {
        let mut transaction = self.db.begin().await?;
        let current = lock_epic(&mut transaction, viewer, id).await?;
        if current.is_archived() == archived {
            return Ok(current);
        }
        repository::set_archived(&mut *transaction, id, archived)
            .await
            .map_err(name_conflict)?;
        let epic = reload(&mut transaction, id).await?;
        transaction.commit().await?;

        tracing::info!(epic_id = %id, actor_id = %viewer.user_id, archived, "epic archive state changed");
        Ok(epic)
    }
}
