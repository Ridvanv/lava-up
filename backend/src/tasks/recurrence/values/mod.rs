//! The recurrence rule: validated values and the calendar arithmetic that
//! finds each occurrence's date. Dates only; the time of day and the time
//! zone belong to the scheduler.

mod calendar;
mod validate;

use calendar::clamped;

#[cfg(test)]
mod tests;

use time::{Date, Duration};

use super::model::Unit;

const MAX_EVERY: i32 = 99;
const MAX_OCCURRENCES: i32 = 1000;

/// A checked rule. Week rules have `weekdays`; month rules have `month_day`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub unit: Unit,
    pub every: i32,
    /// ISO weekdays (1 = Monday), ascending and distinct.
    pub weekdays: Vec<u8>,
    pub month_day: Option<u8>,
    pub ends_on: Option<Date>,
    pub max_occurrences: Option<i32>,
}

impl Rule {
    /// The first date after `date` the rule produces; `None` past the end of
    /// the calendar.
    pub fn next_after(&self, date: Date) -> Option<Date> {
        match self.unit {
            Unit::Day => date.checked_add(Duration::days(i64::from(self.every))),
            Unit::Week => self.next_week(date),
            Unit::Month => self.next_month(date),
            Unit::Year => clamped(
                date.year().checked_add(self.every)?,
                date.month(),
                date.day(),
            ),
        }
    }

    /// The first date the rule produces after `date` that is not before
    /// `today`. Dates already past are skipped, not produced one by one.
    pub fn next_on_or_after(&self, date: Date, today: Date) -> Option<Date> {
        if self.unit == Unit::Day && date < today {
            let every = i64::from(self.every);
            let steps = ((today - date).whole_days() + every - 1) / every;
            return date.checked_add(Duration::days(steps * every));
        }
        let mut next = self.next_after(date)?;
        while next < today {
            next = self.next_after(next)?;
        }
        Some(next)
    }

    /// Whether an occurrence on `date`, numbered `occurrence_no`, is within
    /// the rule's end.
    pub fn allows(&self, date: Date, occurrence_no: i32) -> bool {
        self.ends_on.is_none_or(|end| date <= end)
            && self.max_occurrences.is_none_or(|max| occurrence_no <= max)
    }
}
