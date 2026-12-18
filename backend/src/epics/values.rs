//! Validated epic values. Constructing one guarantees the value is valid.

use time::Date;

use crate::validation::{hex_color, optional_multi_line_text, single_line_text};

const MAX_NAME_CHARS: usize = 100;
const MAX_DESCRIPTION_CHARS: usize = 20_000;
/// Indigo, used when an epic is created without a color.
const DEFAULT_COLOR: &str = "#6366f1";

/// 1 to 100 characters after trimming, no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpicName(String);

impl EpicName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_NAME_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Markdown, up to 20,000 characters. Blank means "no description".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpicDescription(String);

impl EpicDescription {
    /// `Ok(None)` for a blank description.
    pub fn parse(raw: &str) -> Result<Option<Self>, String> {
        Ok(optional_multi_line_text(raw, MAX_DESCRIPTION_CHARS)?.map(Self))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A hex color, `#rrggbb`, stored lowercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpicColor(String);

impl EpicColor {
    pub fn parse(raw: &str) -> Result<Self, String> {
        hex_color(raw).map(Self)
    }

    pub fn default_color() -> Self {
        Self(DEFAULT_COLOR.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The target date is not before the start date (either may be missing).
pub fn check_dates(start: Option<Date>, target: Option<Date>) -> Result<(), String> {
    match (start, target) {
        (Some(start), Some(target)) if target < start => {
            Err("must be on or after start_date".into())
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use time::Month;

    use super::*;

    #[test]
    fn names_descriptions_and_colors_are_validated() {
        assert_eq!(
            EpicName::parse(" Login ").map(|name| name.0),
            Ok("Login".into())
        );
        assert!(EpicName::parse(&"x".repeat(101)).is_err());
        assert_eq!(EpicDescription::parse(" "), Ok(None));
        assert_eq!(
            EpicColor::parse("#ABCDEF").map(|color| color.0),
            Ok("#abcdef".into())
        );
        assert!(EpicColor::parse("red").is_err());
        assert_eq!(EpicColor::default_color().0, "#6366f1");
    }

    #[test]
    fn target_dates_are_not_before_start_dates() {
        let day = |day| Date::from_calendar_date(2026, Month::December, day).unwrap();
        assert!(check_dates(Some(day(1)), Some(day(1))).is_ok());
        assert!(check_dates(Some(day(2)), Some(day(1))).is_err());
        assert!(check_dates(None, Some(day(1))).is_ok());
    }
}
