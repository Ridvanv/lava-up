//! Calendar arithmetic of the rule's units: weeks, months, and the dates
//! clamped to a month's end.

use time::{Date, Duration, Month};

use super::Rule;

impl Rule {
    pub(super) fn next_week(&self, date: Date) -> Option<Date> {
        let anchor_monday = monday_of(date)?;
        let window = 7 * self.every + 7;
        let mut day = date;
        for _ in 0..window {
            day = day.checked_add(Duration::days(1))?;
            let weeks_apart = (monday_of(day)? - anchor_monday).whole_weeks();
            if weeks_apart % i64::from(self.every) == 0
                && self.weekdays.contains(&day.weekday().number_from_monday())
            {
                return Some(day);
            }
        }
        None
    }

    pub(super) fn next_month(&self, date: Date) -> Option<Date> {
        let day = self.month_day?;
        let this_month = clamped(date.year(), date.month(), day)?;
        if this_month > date {
            return Some(this_month);
        }
        let months =
            date.year().checked_mul(12)? + i32::from(u8::from(date.month())) - 1 + self.every;
        clamped(
            months.div_euclid(12),
            month_of(months.rem_euclid(12) + 1)?,
            day,
        )
    }
}

/// `day` of `month` in `year`, clamped to the month's last day.
pub(super) fn clamped(year: i32, month: Month, day: u8) -> Option<Date> {
    Date::from_calendar_date(year, month, day.min(month.length(year))).ok()
}

fn month_of(number: i32) -> Option<Month> {
    u8::try_from(number)
        .ok()
        .and_then(|number| Month::try_from(number).ok())
}

fn monday_of(date: Date) -> Option<Date> {
    date.checked_sub(Duration::days(i64::from(
        date.weekday().number_days_from_monday(),
    )))
}
