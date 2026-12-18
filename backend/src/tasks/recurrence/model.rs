//! Recurrence domain types. The enums are stored as Postgres enums.

use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

/// What a rule repeats by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "tasks.recurrence_unit", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Day,
    Week,
    Month,
    Year,
}

/// When the next occurrence is created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "tasks.recurrence_mode", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// When this occurrence is completed.
    OnComplete,
    /// On its own date, whatever its status.
    OnSchedule,
}

/// A stored series, built by SQL. `rule()` gives its typed rule.
#[derive(Debug, Clone)]
pub struct Series {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub group_id: Uuid,
    /// The latest occurrence; the next one is copied from it.
    pub latest_task_id: Option<Uuid>,
    pub mode: Mode,
    pub unit: Unit,
    pub every: i32,
    pub weekdays: Option<Vec<i16>>,
    pub month_day: Option<i16>,
    pub ends_on: Option<Date>,
    pub max_occurrences: Option<i32>,
    pub copy_subtasks: bool,
    pub occurrences: i32,
    pub schedule_version: i32,
    pub stopped_at: Option<OffsetDateTime>,
}

impl Series {
    pub fn rule(&self) -> super::values::Rule {
        super::values::Rule {
            unit: self.unit,
            every: self.every,
            weekdays: self
                .weekdays
                .iter()
                .flatten()
                .filter_map(|day| u8::try_from(*day).ok())
                .collect(),
            month_day: self.month_day.and_then(|day| u8::try_from(day).ok()),
            ends_on: self.ends_on,
            max_occurrences: self.max_occurrences,
        }
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped_at.is_some()
    }
}
