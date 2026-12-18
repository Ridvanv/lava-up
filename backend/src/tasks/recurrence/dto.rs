//! Request and response bodies for recurring tasks.

use serde::{Deserialize, Serialize};
use time::Date;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    model::{Mode, Unit},
    service::RecurrenceView,
    values::Rule,
};
use crate::{
    error::{AppError, AppResult},
    tasks::values::parse_date,
    validation::day_text,
};

/// A recurrence rule. Set it on a top-level task with a start or due date.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RecurrenceRequest {
    pub mode: Mode,
    pub unit: Unit,
    /// Every N days, weeks, months or years (1 to 99).
    #[schema(example = 1)]
    pub every: i32,
    /// Weekly rules only: ISO weekdays, 1 = Monday to 7 = Sunday.
    pub weekdays: Option<Vec<u8>>,
    /// Monthly rules only: the day of the month, 1 to 31. A shorter month
    /// uses its last day.
    pub month_day: Option<u8>,
    /// The last date an occurrence may have, `YYYY-MM-DD`.
    #[schema(example = "2027-12-31")]
    pub ends_on: Option<String>,
    /// The most occurrences in all, the first one included (1 to 1000).
    pub max_occurrences: Option<i32>,
    /// Copy the subtasks, with their checklists, into each occurrence.
    #[serde(default)]
    pub copy_subtasks: bool,
}

impl RecurrenceRequest {
    /// The mode, the checked rule and whether subtasks are copied, for a
    /// first occurrence on `anchor`.
    pub fn into_parts(self, anchor: Date) -> AppResult<(Mode, Rule, bool)> {
        let ends_on = self
            .ends_on
            .as_deref()
            .map(parse_date)
            .transpose()
            .map_err(|message| AppError::field("ends_on", message))?;
        let rule = Rule::new(
            self.unit,
            self.every,
            self.weekdays,
            self.month_day,
            ends_on,
            self.max_occurrences,
            anchor,
        )?;
        Ok((self.mode, rule, self.copy_subtasks))
    }
}

#[derive(Serialize, ToSchema)]
pub struct RecurrenceResponse {
    pub id: Uuid,
    pub mode: Mode,
    pub unit: Unit,
    pub every: i32,
    pub weekdays: Option<Vec<u8>>,
    pub month_day: Option<u8>,
    #[serde(serialize_with = "day_text::serialize_option")]
    pub ends_on: Option<Date>,
    pub max_occurrences: Option<i32>,
    pub copy_subtasks: bool,
    /// Occurrences created so far, the first one included.
    pub occurrences: i32,
    /// The latest occurrence; the next one is copied from it.
    pub latest_task_id: Option<Uuid>,
    /// The date the next occurrence falls on; `null` when there is none.
    #[serde(serialize_with = "day_text::serialize_option")]
    pub next_occurrence_on: Option<Date>,
    /// Stopped by a user, or ended by its rule.
    pub stopped: bool,
}

impl From<RecurrenceView> for RecurrenceResponse {
    fn from(view: RecurrenceView) -> Self {
        let series = view.series;
        let rule = series.rule();
        Self {
            id: series.id,
            mode: series.mode,
            unit: series.unit,
            every: series.every,
            weekdays: series.weekdays.is_some().then_some(rule.weekdays),
            month_day: rule.month_day,
            ends_on: rule.ends_on,
            max_occurrences: rule.max_occurrences,
            copy_subtasks: series.copy_subtasks,
            occurrences: series.occurrences,
            latest_task_id: series.latest_task_id,
            next_occurrence_on: view.next_occurrence_on,
            stopped: series.stopped_at.is_some(),
        }
    }
}
