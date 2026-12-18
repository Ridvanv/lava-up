//! Scheduling: which date an occurrence falls on, and the job queued for the
//! one after it. Missed dates are skipped by `on_schedule` series, so a stalled
//! worker creates one task, not a burst.

use sqlx::PgConnection;
use time::Date;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    jobs::{self, Job, OccurrenceJob},
    tasks::{
        model::Task,
        recurrence::{
            model::{Mode, Series},
            repository::schedule,
            values::Rule,
        },
    },
};

/// The key of the job that creates occurrence `occurrence_no` under one rule version.
pub fn occurrence_key(series_id: Uuid, schedule_version: i32, occurrence_no: i32) -> String {
    format!("recurrence:{series_id}:{schedule_version}:{occurrence_no}")
}

/// The start or due date an occurrence's schedule follows.
pub(super) fn anchor_of(task: &Task) -> Option<Date> {
    task.start_date.or(task.due_date)
}

/// The date of the occurrence after the one on `anchor`.
pub(super) fn next_date(rule: &Rule, mode: Mode, anchor: Date, today: Date) -> Option<Date> {
    match mode {
        Mode::OnSchedule => rule.next_on_or_after(anchor, today),
        Mode::OnComplete => rule.next_after(anchor),
    }
}

/// Queues the occurrence after the one on `anchor` for its own date, if the
/// rule has one left. `series.occurrences` is the latest occurrence's number.
pub(super) async fn schedule_next(
    connection: &mut PgConnection,
    series: &Series,
    anchor: Date,
) -> AppResult<()> {
    let zone = schedule::workspace_zone(&mut *connection, series.workspace_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let today = schedule::local_today(&mut *connection, &zone).await?;
    let rule = series.rule();
    let next_no = series.occurrences + 1;
    let Some(next) = rule.next_on_or_after(anchor, today) else {
        return Ok(());
    };
    if !rule.allows(next, next_no) {
        return Ok(());
    }
    let run_at = schedule::local_midnight(&mut *connection, &zone, next).await?;
    let job = Job::RecurrenceOccurrence(OccurrenceJob {
        series_id: series.id,
        occurrence_no: next_no,
        schedule_version: series.schedule_version,
    });
    let key = occurrence_key(series.id, series.schedule_version, next_no);
    jobs::enqueue(connection, &job, &key, Some(run_at)).await?;
    Ok(())
}
