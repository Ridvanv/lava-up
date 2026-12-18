//! Recurring tasks: setting and stopping a rule. The task a rule is set on
//! becomes the series' first occurrence, and later occurrences are copies that
//! background jobs create (see `occurrence`).
//!
//! The rule follows the task's start date, or its due date when there is no
//! start date, so a task needs one of them. Changing a rule takes the task's
//! group lock and the edit rights of the task. Archived tasks cannot be made
//! into occurrences; stopping a series works anywhere.

mod occurrence;
mod schedule;

pub(in crate::tasks) use occurrence::after_status_change;
pub use schedule::occurrence_key;

use sqlx::{PgConnection, PgPool};
use time::Date;
use uuid::Uuid;

use super::{
    dto::RecurrenceRequest,
    model::{Mode, Series},
    repository::{self, NewSeries},
};
use crate::{
    error::{AppError, AppResult},
    tasks::{
        TaskService, repository as task_rows,
        service::{TaskEditor, ensure_active, lock_task},
    },
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct RecurrenceService {
    db: PgPool,
    tasks: TaskService,
}

/// A series with the date its next occurrence falls on.
pub struct RecurrenceView {
    pub series: Series,
    pub next_occurrence_on: Option<Date>,
}

impl RecurrenceService {
    pub fn new(db: PgPool, tasks: TaskService) -> Self {
        Self { db, tasks }
    }

    /// The task's series, or `None` if the task does not repeat. `404` if the
    /// task is not visible.
    pub async fn get(&self, viewer: Viewer, task_id: Uuid) -> AppResult<Option<RecurrenceView>> {
        self.tasks.get(viewer, task_id).await?;
        let Some(series_id) = repository::of_task(&self.db, task_id).await? else {
            return Ok(None);
        };
        let mut connection = self.db.acquire().await?;
        let series = repository::find(&mut *connection, series_id)
            .await?
            .ok_or(AppError::NotFound)?;
        let next_occurrence_on = next_occurrence_on(&mut connection, &series).await?;
        Ok(Some(RecurrenceView {
            series,
            next_occurrence_on,
        }))
    }

    /// Sets the task's rule. A task that is not in a series starts one and
    /// becomes its first occurrence (the flag is `true`); a task in a series
    /// changes the series' rule, from its latest occurrence.
    pub async fn set(
        &self,
        editor: TaskEditor,
        task_id: Uuid,
        request: RecurrenceRequest,
    ) -> AppResult<(RecurrenceView, bool)> {
        let mut transaction = self.db.begin().await?;
        let task = lock_task(&mut transaction, editor.viewer, task_id).await?;
        editor.ensure_may_edit(&task)?;
        ensure_active(&task)?;
        if task.parent_task_id.is_some() {
            return Err(AppError::conflict(
                "Subtasks cannot repeat. Set recurrence on the top-level task.",
            ));
        }
        let existing = repository::of_task(&mut *transaction, task_id).await?;
        let latest = match existing {
            Some(series_id) => {
                let series = repository::find(&mut *transaction, series_id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                let latest_id = series.latest_task_id.ok_or(AppError::conflict(
                    "The series has no latest occurrence to repeat.",
                ))?;
                let latest = task_rows::find(&mut *transaction, latest_id)
                    .await?
                    .ok_or(AppError::NotFound)?;
                ensure_active(&latest)?;
                latest
            }
            None => task.clone(),
        };
        let anchor = schedule::anchor_of(&latest).ok_or_else(|| {
            AppError::field("start_date", "set a start or due date: the rule follows it")
        })?;
        let (mode, rule, copy_subtasks) = request.into_parts(anchor)?;
        let (series_id, created) = match existing {
            Some(series_id) => {
                repository::update_rule(&mut *transaction, series_id, mode, &rule, copy_subtasks)
                    .await?;
                (series_id, false)
            }
            None => {
                let new = NewSeries {
                    workspace_id: task.workspace_id,
                    group_id: task.group_id,
                    latest_task_id: task.id,
                    mode,
                    rule: &rule,
                    copy_subtasks,
                    created_by: editor.viewer.user_id,
                };
                let series_id = repository::insert(&mut transaction, &new).await?;
                repository::attach(&mut *transaction, task.id, series_id, 1).await?;
                (series_id, true)
            }
        };
        let series = repository::find(&mut *transaction, series_id)
            .await?
            .ok_or(AppError::NotFound)?;
        if series.mode == Mode::OnSchedule {
            schedule::schedule_next(&mut transaction, &series, anchor).await?;
        }
        let next_occurrence_on = next_occurrence_on(&mut transaction, &series).await?;
        transaction.commit().await?;
        Ok((
            RecurrenceView {
                series,
                next_occurrence_on,
            },
            created,
        ))
    }

    /// Stops the task's series. Existing occurrences stay; no more are created.
    pub async fn stop(&self, editor: TaskEditor, task_id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let task = lock_task(&mut transaction, editor.viewer, task_id).await?;
        editor.ensure_may_edit(&task)?;
        let series_id = repository::of_task(&mut *transaction, task_id)
            .await?
            .ok_or(AppError::NotFound)?;
        repository::stop(&mut *transaction, series_id).await?;
        transaction.commit().await?;
        Ok(())
    }
}

/// The date the series' next occurrence falls on, from its latest occurrence.
/// `None` when the series is stopped or its rule has no more dates.
async fn next_occurrence_on(
    connection: &mut PgConnection,
    series: &Series,
) -> AppResult<Option<Date>> {
    if series.is_stopped() {
        return Ok(None);
    }
    let Some(latest_id) = series.latest_task_id else {
        return Ok(None);
    };
    let Some(latest) = task_rows::find(&mut *connection, latest_id).await? else {
        return Ok(None);
    };
    let Some(anchor) = schedule::anchor_of(&latest) else {
        return Ok(None);
    };
    let zone = repository::schedule::workspace_zone(&mut *connection, series.workspace_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let today = repository::schedule::local_today(&mut *connection, &zone).await?;
    let rule = series.rule();
    Ok(schedule::next_date(&rule, series.mode, anchor, today)
        .filter(|next| rule.allows(*next, series.occurrences + 1)))
}
