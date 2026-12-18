//! Occurrences: the job that copies the latest occurrence, the schedule that
//! queues the next one, and the hook that queues it when a task completes.
//!
//! Dates: an occurrence falls on the rule's next date after the latest one's
//! anchor (its start date, or due date). An `on_schedule` series skips dates
//! that have passed, so a stalled worker creates one task, not a burst. A
//! job is queued once per series, rule version and occurrence number.

use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    RecurrenceService,
    schedule::{anchor_of, next_date, occurrence_key, schedule_next},
};
use crate::{
    error::{AppError, AppResult},
    groups,
    infra::BoxFuture,
    jobs::{self, Job, OccurrenceJob},
    statuses::{self, model::StatusCategory},
    tasks::{
        recurrence::{
            model::{Mode, Series},
            repository::{
                self,
                copy::{OccurrenceCopy, copy_occurrence},
                schedule,
            },
        },
        repository as task_rows,
        repository::order,
    },
};

/// Queues the next occurrence when a task of an `on_complete` series reaches a
/// Completed status. Only the latest occurrence repeats, so completing an
/// older one, or completing the latest twice, queues nothing new.
pub(in crate::tasks) async fn after_status_change(
    connection: &mut PgConnection,
    task_id: Uuid,
    status_id: Uuid,
) -> AppResult<()> {
    let completed = statuses::repository::find(&mut *connection, status_id)
        .await?
        .is_some_and(|status| matches!(status.category, StatusCategory::Completed));
    if !completed {
        return Ok(());
    }
    let Some(link) = repository::occurrence_link(&mut *connection, task_id).await? else {
        return Ok(());
    };
    let is_latest = link.latest_task_id == Some(task_id) && link.occurrence_no == link.occurrences;
    if link.mode != Mode::OnComplete || link.stopped_at.is_some() || !is_latest {
        return Ok(());
    }
    let next_no = link.occurrences + 1;
    let job = Job::RecurrenceOccurrence(OccurrenceJob {
        series_id: link.series_id,
        occurrence_no: next_no,
        schedule_version: link.schedule_version,
    });
    let key = occurrence_key(link.series_id, link.schedule_version, next_no);
    jobs::enqueue(connection, &job, &key, None).await?;
    Ok(())
}

impl RecurrenceService {
    /// Creates occurrence `job.occurrence_no`, copied from the latest one and
    /// dated by the rule. Does nothing when the series was stopped or changed,
    /// or already has that occurrence. Ends the series when its rule has no
    /// more dates, or its latest occurrence was archived or lost its date.
    /// `409` when the group is archived: the job is retried later.
    pub(super) async fn create_occurrence(&self, job: OccurrenceJob) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let Some(peek) = repository::find(&mut *transaction, job.series_id).await? else {
            return Ok(());
        };
        // The system acts for every group, so the lock needs no member check.
        groups::repository::lock_visible(&mut *transaction, peek.group_id, Uuid::nil(), true)
            .await?
            .ok_or(AppError::NotFound)?
            .ensure_changeable()?;
        let Some(series) = repository::lock(&mut transaction, job.series_id).await? else {
            return Ok(());
        };
        let stale = series.is_stopped()
            || series.schedule_version != job.schedule_version
            || series.occurrences + 1 != job.occurrence_no;
        if stale {
            return Ok(());
        }
        let zone = schedule::workspace_zone(&mut *transaction, series.workspace_id)
            .await?
            .ok_or(AppError::NotFound)?;
        let today = schedule::local_today(&mut *transaction, &zone).await?;
        let rule = series.rule();
        let latest = match series.latest_task_id {
            Some(latest_id) => task_rows::find(&mut *transaction, latest_id).await?,
            None => None,
        }
        .filter(|task| !task.is_archived());
        let next = latest
            .as_ref()
            .and_then(anchor_of)
            .and_then(|anchor| {
                next_date(&rule, series.mode, anchor, today).map(|next| (anchor, next))
            })
            .filter(|(_, next)| rule.allows(*next, job.occurrence_no));
        let (Some(latest), Some((anchor, next))) = (latest, next) else {
            repository::stop(&mut *transaction, series.id).await?;
            transaction.commit().await?;
            return Ok(());
        };
        let status_id = statuses::repository::default_of(&mut *transaction, peek.group_id).await?;
        let position = order::end_position(&mut *transaction, peek.group_id, None).await?;
        let copy = OccurrenceCopy {
            origin_id: latest.id,
            group_id: peek.group_id,
            workspace_id: series.workspace_id,
            series_id: series.id,
            occurrence_no: job.occurrence_no,
            shift_days: (next - anchor).whole_days(),
            copy_subtasks: series.copy_subtasks,
            status_id,
            position,
        };
        let created = copy_occurrence(&mut transaction, &copy).await?;
        repository::advance(&mut *transaction, series.id, created, job.occurrence_no).await?;
        if series.mode == Mode::OnSchedule {
            let advanced = Series {
                latest_task_id: Some(created),
                occurrences: job.occurrence_no,
                ..series.clone()
            };
            schedule_next(&mut transaction, &advanced, next).await?;
        }
        transaction.commit().await?;
        tracing::info!(series_id = %series.id, occurrence_no = job.occurrence_no, task_id = %created, "recurring occurrence created");
        Ok(())
    }
}

impl jobs::Handler for RecurrenceService {
    fn handle<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, anyhow::Result<()>> {
        Box::pin(async move {
            match job {
                Job::RecurrenceOccurrence(occurrence) => self
                    .create_occurrence(*occurrence)
                    .await
                    .map_err(anyhow::Error::from),
                // The live wrapper dispatches reminders and automations to
                // their own services; this handler is only reached for its own kind.
                Job::TimerReminder(_)
                | Job::AutomationActivity(_)
                | Job::AutomationDueDate(_)
                | Job::DocPageSync(_)
                | Job::OneDriveBackup(_) => Ok(()),
            }
        })
    }
}
