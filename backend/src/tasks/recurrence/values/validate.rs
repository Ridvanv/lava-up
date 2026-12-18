//! Checks a rule's shape and its end when it is set.

use time::Date;

use super::{MAX_EVERY, MAX_OCCURRENCES, Rule};
use crate::{
    error::{AppError, AppResult},
    tasks::recurrence::model::Unit,
};

impl Rule {
    /// Checks the rule's shape and its end against the first occurrence's
    /// date (`anchor`). `422` names the field at fault.
    pub fn new(
        unit: Unit,
        every: i32,
        weekdays: Option<Vec<u8>>,
        month_day: Option<u8>,
        ends_on: Option<Date>,
        max_occurrences: Option<i32>,
        anchor: Date,
    ) -> AppResult<Self> {
        if !(1..=MAX_EVERY).contains(&every) {
            return Err(AppError::field(
                "every",
                format!("must be between 1 and {MAX_EVERY}"),
            ));
        }
        let weekdays = match (unit, weekdays) {
            (Unit::Week, Some(days)) => normalized_weekdays(days)?,
            (Unit::Week, None) => {
                return Err(AppError::field("weekdays", "is required for weekly rules"));
            }
            (_, Some(_)) => {
                return Err(AppError::field("weekdays", "only applies to weekly rules"));
            }
            (_, None) => Vec::new(),
        };
        let month_day = match (unit, month_day) {
            (Unit::Month, Some(day)) if (1..=31).contains(&day) => Some(day),
            (Unit::Month, _) => {
                return Err(AppError::field(
                    "month_day",
                    "must be a day from 1 to 31 for monthly rules",
                ));
            }
            (_, Some(_)) => {
                return Err(AppError::field(
                    "month_day",
                    "only applies to monthly rules",
                ));
            }
            (_, None) => None,
        };
        if ends_on.is_some_and(|end| end <= anchor) {
            return Err(AppError::field(
                "ends_on",
                "must be after the first occurrence's date",
            ));
        }
        if max_occurrences.is_some_and(|max| !(1..=MAX_OCCURRENCES).contains(&max)) {
            return Err(AppError::field(
                "max_occurrences",
                format!("must be between 1 and {MAX_OCCURRENCES}"),
            ));
        }
        Ok(Self {
            unit,
            every,
            weekdays,
            month_day,
            ends_on,
            max_occurrences,
        })
    }
}

fn normalized_weekdays(mut days: Vec<u8>) -> AppResult<Vec<u8>> {
    days.sort_unstable();
    days.dedup();
    if days.is_empty() || days.iter().any(|day| !(1..=7).contains(day)) {
        return Err(AppError::field(
            "weekdays",
            "must be ISO weekdays from 1 (Monday) to 7 (Sunday)",
        ));
    }
    Ok(days)
}
