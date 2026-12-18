//! Creating and editing sprints (`sprints.manage`).

use time::Date;
use uuid::Uuid;

use super::{SprintService, ensure_active_user, lock_group, lock_sprint, reload, write_error};
use crate::{
    error::{AppError, AppResult},
    sprints::{
        model::{Sprint, SprintStatus},
        repository::{self, NewSprint, SprintChanges},
        values::{SprintDates, SprintGoal, SprintName},
    },
    workspaces::model::Viewer,
};

pub struct CreateSprint {
    pub name: SprintName,
    pub goal: Option<SprintGoal>,
    pub dates: SprintDates,
    pub lead_id: Uuid,
}

/// `None` leaves a field unchanged; `goal: Some(None)` clears the goal.
/// Dates are checked against each other after merging with the current ones.
pub struct UpdateSprint {
    pub name: Option<SprintName>,
    pub goal: Option<Option<SprintGoal>>,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    pub lead_id: Option<Uuid>,
}

impl SprintService {
    /// Plans a new sprint in the group.
    pub async fn create(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        command: CreateSprint,
    ) -> AppResult<Sprint> {
        let mut transaction = self.db.begin().await?;
        lock_group(&mut transaction, viewer, group_id).await?;
        ensure_active_user(&mut transaction, command.lead_id).await?;
        let new_sprint = NewSprint {
            group_id,
            name: command.name.as_str(),
            goal: command.goal.as_ref().map(SprintGoal::as_str),
            start_date: command.dates.start(),
            end_date: command.dates.end(),
            lead_id: command.lead_id,
            created_by: viewer.user_id,
        };
        let id = repository::insert(&mut *transaction, &new_sprint)
            .await
            .map_err(write_error)?;
        let sprint = reload(&mut transaction, id).await?;
        transaction.commit().await?;

        tracing::info!(sprint_id = %id, %group_id, actor_id = %viewer.user_id, "sprint created");
        Ok(sprint)
    }

    /// Edits a planned or active sprint. A change that changes nothing writes
    /// nothing.
    pub async fn update(
        &self,
        viewer: Viewer,
        id: Uuid,
        command: UpdateSprint,
    ) -> AppResult<Sprint> {
        let mut transaction = self.db.begin().await?;
        let current = lock_sprint(&mut transaction, viewer, id).await?;
        if current.status == SprintStatus::Completed {
            return Err(AppError::conflict("Completed sprints cannot be changed."));
        }
        let dates = SprintDates::new(
            command.start_date.unwrap_or(current.start_date),
            command.end_date.unwrap_or(current.end_date),
        )
        .map_err(|_| match command.end_date {
            Some(_) => AppError::field("end_date", "must be on or after start_date"),
            None => AppError::field("start_date", "must be on or before end_date"),
        })?;
        let changes = SprintChanges {
            name: command.name.as_ref().map(SprintName::as_str),
            goal: command
                .goal
                .as_ref()
                .map(|goal| goal.as_ref().map(SprintGoal::as_str)),
            start_date: command.start_date,
            end_date: command.end_date,
            lead_id: command.lead_id,
        };
        if !changes_anything(&current, &changes, dates) {
            return Ok(current);
        }
        if let Some(lead_id) = changes.lead_id {
            ensure_active_user(&mut transaction, lead_id).await?;
        }
        repository::update(&mut *transaction, id, &changes)
            .await
            .map_err(write_error)?;
        let sprint = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(sprint)
    }
}

fn changes_anything(current: &Sprint, changes: &SprintChanges<'_>, dates: SprintDates) -> bool {
    let current_lead = current.lead.as_ref().map(|lead| lead.user_id);
    changes.name.is_some_and(|name| name != current.name)
        || changes
            .goal
            .is_some_and(|goal| goal != current.goal.as_deref())
        || dates.start() != current.start_date
        || dates.end() != current.end_date
        || changes
            .lead_id
            .is_some_and(|lead_id| Some(lead_id) != current_lead)
}
