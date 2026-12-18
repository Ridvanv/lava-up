//! Request bodies for time tracking.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;

use crate::{
    error::{AppError, AppResult},
    tasks::tracking::{
        service::EntryChanges,
        values::{self, ManualSpan},
    },
};

/// A time entry logged after the fact.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ManualEntryRequest {
    /// When the work started (RFC 3339).
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
    /// How long the work took: 1 second to 1 day.
    #[schema(example = 5400)]
    pub duration_seconds: i64,
    /// Up to 500 characters; blank means no note.
    pub note: Option<String>,
}

impl ManualEntryRequest {
    pub fn into_parts(self) -> AppResult<(ManualSpan, Option<String>)> {
        let span = ManualSpan::parse(self.started_at, self.duration_seconds)
            .map_err(|message| AppError::field("duration_seconds", message))?;
        let note = self
            .note
            .as_deref()
            .map(values::note)
            .transpose()
            .map_err(|message| AppError::field("note", message))?
            .flatten();
        Ok((span, note))
    }
}

/// Starts a timer on a task.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct StartTimerRequest {
    /// Up to 500 characters; blank means no note.
    pub note: Option<String>,
}

impl StartTimerRequest {
    pub fn into_note(self) -> AppResult<Option<String>> {
        Ok(self
            .note
            .as_deref()
            .map(values::note)
            .transpose()
            .map_err(|message| AppError::field("note", message))?
            .flatten())
    }
}

/// Changes to an entry. Leave a field out to keep it; a blank note clears it.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateEntryRequest {
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub started_at: Option<OffsetDateTime>,
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub ended_at: Option<OffsetDateTime>,
    pub note: Option<String>,
}

impl UpdateEntryRequest {
    pub fn into_changes(self) -> AppResult<EntryChanges> {
        let note = self
            .note
            .as_deref()
            .map(values::note)
            .transpose()
            .map_err(|message| AppError::field("note", message))?;
        Ok(EntryChanges {
            started_at: self.started_at,
            ended_at: self.ended_at,
            note,
        })
    }
}

/// A task's estimate in minutes. `null` means none.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EstimateBody {
    /// From 0 to one year of minutes; `null` clears the estimate.
    #[schema(example = 240)]
    pub minutes: Option<i32>,
}

impl EstimateBody {
    pub fn into_minutes(self) -> AppResult<Option<i32>> {
        values::estimate(self.minutes).map_err(|message| AppError::field("minutes", message))
    }
}

/// The month a task is planned in (the planning overview). `null` takes it out of every month.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PlannedMonthBody {
    /// Any day of the month as `YYYY-MM-DD`; stored and returned as the month's first day.
    #[schema(example = "2026-11-01")]
    pub planned_month: Option<String>,
}

impl PlannedMonthBody {
    pub fn into_month(self) -> AppResult<Option<time::Date>> {
        self.planned_month
            .as_deref()
            .map(|raw| {
                crate::tasks::values::parse_date(raw)
                    .map(|date| date.replace_day(1).unwrap_or(date))
                    .map_err(|message| AppError::field("planned_month", message))
            })
            .transpose()
    }
}
