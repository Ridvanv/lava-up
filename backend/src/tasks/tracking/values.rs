//! Validated time tracking values. Constructing one guarantees the value is valid.

use time::{Date, Duration, OffsetDateTime, format_description::well_known::Iso8601};

use crate::validation::optional_multi_line_text;

const MAX_NOTE_CHARS: usize = 500;
/// The longest manual entry: one working day. Longer work is logged as several entries.
const MAX_MANUAL_SECONDS: i64 = 24 * 60 * 60;
/// The longest estimate: one year of work.
const MAX_ESTIMATE_MINUTES: i32 = 365 * 24 * 60;
/// The longest date range a "my time" query covers, both ends included.
const MAX_RANGE_DAYS: i64 = 366;

/// An optional note: 500 characters at most, line breaks allowed. Blank means
/// no note, so an empty string clears one.
pub fn note(raw: &str) -> Result<Option<String>, String> {
    optional_multi_line_text(raw, MAX_NOTE_CHARS)
}

/// The start and end of a manual entry, from its start and duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManualSpan {
    pub started_at: OffsetDateTime,
    pub ended_at: OffsetDateTime,
}

impl ManualSpan {
    /// The duration is 1 second to one day.
    pub fn parse(started_at: OffsetDateTime, duration_seconds: i64) -> Result<Self, String> {
        if !(1..=MAX_MANUAL_SECONDS).contains(&duration_seconds) {
            return Err(format!(
                "must be between 1 and {MAX_MANUAL_SECONDS} seconds"
            ));
        }
        Ok(Self {
            started_at,
            ended_at: started_at + Duration::seconds(duration_seconds),
        })
    }
}

/// An entry must end after it starts. A running entry (no end) always passes.
pub fn ensure_order(
    started_at: OffsetDateTime,
    ended_at: Option<OffsetDateTime>,
) -> Result<(), String> {
    match ended_at {
        Some(ended_at) if ended_at <= started_at => Err("must be after started_at".into()),
        _ => Ok(()),
    }
}

/// An estimate of 0 to one year, in minutes. `None` clears it.
pub fn estimate(minutes: Option<i32>) -> Result<Option<i32>, String> {
    match minutes {
        Some(value) if !(0..=MAX_ESTIMATE_MINUTES).contains(&value) => Err(format!(
            "must be between 0 and {MAX_ESTIMATE_MINUTES} minutes"
        )),
        other => Ok(other),
    }
}

/// A date in `YYYY-MM-DD` form.
pub fn parse_day(raw: &str) -> Result<Date, String> {
    Date::parse(raw, &Iso8601::DATE).map_err(|_| "must be a date as YYYY-MM-DD".into())
}

/// Days in the workspace time zone, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayRange {
    pub from: Date,
    pub to: Date,
}

impl DayRange {
    /// `to` is not before `from`, and the range covers at most a year.
    pub fn new(from: Date, to: Date) -> Result<Self, String> {
        if to < from {
            return Err("must not be before from".into());
        }
        if (to - from).whole_days() >= MAX_RANGE_DAYS {
            return Err(format!("must be at most {MAX_RANGE_DAYS} days after from"));
        }
        Ok(Self { from, to })
    }
}

#[cfg(test)]
mod tests {
    use time::format_description::well_known::Rfc3339;

    use super::*;

    fn utc(text: &str) -> OffsetDateTime {
        OffsetDateTime::parse(text, &Rfc3339).unwrap()
    }

    #[test]
    fn manual_entries_last_between_one_second_and_one_day() {
        let start = utc("2026-11-02T09:00:00Z");
        assert_eq!(
            ManualSpan::parse(start, 90).map(|span| span.ended_at),
            Ok(utc("2026-11-02T09:01:30Z"))
        );
        assert!(ManualSpan::parse(start, 0).is_err());
        assert!(ManualSpan::parse(start, MAX_MANUAL_SECONDS + 1).is_err());
        assert!(ManualSpan::parse(start, MAX_MANUAL_SECONDS).is_ok());
    }

    #[test]
    fn entries_end_after_they_start() {
        let start = utc("2026-11-02T09:00:00Z");
        assert!(ensure_order(start, None).is_ok());
        assert!(ensure_order(start, Some(start)).is_err());
        assert!(ensure_order(start, Some(start + Duration::seconds(1))).is_ok());
    }

    #[test]
    fn notes_are_optional_and_bounded() {
        assert_eq!(note("   "), Ok(None));
        assert_eq!(note(" Reviewed\nlogs "), Ok(Some("Reviewed\nlogs".into())));
        assert!(note(&"x".repeat(MAX_NOTE_CHARS + 1)).is_err());
    }

    #[test]
    fn estimates_are_minutes_within_a_year() {
        assert_eq!(estimate(None), Ok(None));
        assert_eq!(estimate(Some(0)), Ok(Some(0)));
        assert!(estimate(Some(-1)).is_err());
        assert!(estimate(Some(MAX_ESTIMATE_MINUTES + 1)).is_err());
    }

    #[test]
    fn day_ranges_are_ordered_and_bounded() {
        let first = parse_day("2026-11-01").unwrap();
        let last = parse_day("2026-11-30").unwrap();
        assert!(DayRange::new(first, last).is_ok());
        assert!(DayRange::new(last, first).is_err());
        assert!(DayRange::new(first, first).is_ok());
        assert!(DayRange::new(first, first + Duration::days(MAX_RANGE_DAYS)).is_err());
        assert!(parse_day("2026-02-30").is_err());
        assert!(parse_day("01.11.2026").is_err());
    }
}
