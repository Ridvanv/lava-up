//! Validated sprint values. Constructing one guarantees the value is valid.

use time::Date;

use crate::validation::{optional_multi_line_text, single_line_text};

const MAX_NAME_CHARS: usize = 100;
const MAX_GOAL_CHARS: usize = 2_000;

/// 1 to 100 characters after trimming, no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SprintName(String);

impl SprintName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_NAME_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Markdown, up to 2,000 characters; line breaks and tabs allowed. Blank
/// means "no goal".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SprintGoal(String);

impl SprintGoal {
    /// `Ok(None)` for a blank goal.
    pub fn parse(raw: &str) -> Result<Option<Self>, String> {
        Ok(optional_multi_line_text(raw, MAX_GOAL_CHARS)?.map(Self))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A sprint's date range: the end is on or after the start (a one-day
/// sprint is allowed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SprintDates {
    start: Date,
    end: Date,
}

impl SprintDates {
    pub fn new(start: Date, end: Date) -> Result<Self, String> {
        if end < start {
            return Err("must be on or after start_date".into());
        }
        Ok(Self { start, end })
    }

    pub fn start(self) -> Date {
        self.start
    }

    pub fn end(self) -> Date {
        self.end
    }
}

#[cfg(test)]
mod tests {
    use time::Month;

    use super::*;

    fn november(day: u8) -> Date {
        Date::from_calendar_date(2026, Month::November, day).unwrap()
    }

    #[test]
    fn names_are_trimmed_and_at_most_one_hundred_characters() {
        assert_eq!(
            SprintName::parse(" Sprint 12 ").map(|name| name.0),
            Ok("Sprint 12".into())
        );
        assert!(SprintName::parse(&"x".repeat(100)).is_ok());
        assert!(SprintName::parse(&"x".repeat(101)).is_err());
        assert!(SprintName::parse(" ").is_err());
        assert!(SprintName::parse("two\nlines").is_err());
    }

    #[test]
    fn goals_allow_line_breaks_and_blank_means_none() {
        assert_eq!(
            SprintGoal::parse("Ship login\n- 2FA").map(|goal| goal.map(|goal| goal.0)),
            Ok(Some("Ship login\n- 2FA".into()))
        );
        assert_eq!(SprintGoal::parse("  "), Ok(None));
        assert!(SprintGoal::parse(&"x".repeat(2_001)).is_err());
    }

    #[test]
    fn dates_end_on_or_after_the_start() {
        assert!(SprintDates::new(november(9), november(20)).is_ok());
        assert!(SprintDates::new(november(9), november(9)).is_ok());
        assert!(SprintDates::new(november(9), november(8)).is_err());
    }
}
