//! Validated task values. Constructing one guarantees the value is valid.

use time::{Date, Month};

use crate::{
    groups::values::GroupKey,
    validation::{optional_multi_line_text, single_line_text},
};

const MAX_TITLE_CHARS: usize = 200;
const MAX_DESCRIPTION_CHARS: usize = 20_000;

/// 1 to 200 characters after trimming, no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskTitle(String);

impl TaskTitle {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_TITLE_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Markdown, up to 20,000 characters; line breaks and tabs allowed. Blank
/// means "no description".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDescription(String);

impl TaskDescription {
    /// `Ok(None)` for a blank description.
    pub fn parse(raw: &str) -> Result<Option<Self>, String> {
        Ok(optional_multi_line_text(raw, MAX_DESCRIPTION_CHARS)?.map(Self))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Search text for task lists: trimmed, lowercased, 1 to 200 characters.
/// Matched as plain text (no wildcards) against titles and keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSearch(String);

impl TaskSearch {
    /// `Ok(None)` for blank text (no search).
    pub fn parse(raw: &str) -> Result<Option<Self>, String> {
        let text = raw.trim();
        if text.is_empty() {
            return Ok(None);
        }
        if text.chars().count() > MAX_TITLE_CHARS {
            return Err(format!("must be at most {MAX_TITLE_CHARS} characters"));
        }
        Ok(Some(Self(text.to_lowercase())))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A calendar date in the API's format, `YYYY-MM-DD`.
pub fn parse_date(raw: &str) -> Result<Date, String> {
    let invalid = || "must be a date like 2026-11-19".to_owned();
    let mut parts = raw.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(invalid());
    };
    if year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return Err(invalid());
    }
    let year: i32 = year.parse().map_err(|_| invalid())?;
    let month: u8 = month.parse().map_err(|_| invalid())?;
    let day: u8 = day.parse().map_err(|_| invalid())?;
    let month = Month::try_from(month).map_err(|_| invalid())?;
    Date::from_calendar_date(year, month, day).map_err(|_| invalid())
}

/// Formats a date as `YYYY-MM-DD`.
pub fn format_date(date: Date) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        u8::from(date.month()),
        date.day()
    )
}

/// Serializes an optional date as `YYYY-MM-DD` or `null`.
pub fn serialize_optional_date<S: serde::Serializer>(
    date: &Option<Date>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match date {
        Some(date) => serializer.serialize_str(&format_date(*date)),
        None => serializer.serialize_none(),
    }
}

/// A task key such as `WEB-142` (any case): the group key and the task
/// number. `None` if it is not shaped like a key.
pub fn parse_task_key(raw: &str) -> Option<(GroupKey, i32)> {
    let (group_key, number) = raw.trim().rsplit_once('-')?;
    let group_key = GroupKey::parse(group_key).ok()?;
    let valid_number = !number.is_empty()
        && !number.starts_with('0')
        && number.chars().all(|character| character.is_ascii_digit());
    let number: i32 = valid_number.then(|| number.parse().ok()).flatten()?;
    Some((group_key, number))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_trimmed_and_bounded() {
        assert_eq!(
            TaskTitle::parse("  Fix login ").map(|title| title.0),
            Ok("Fix login".into())
        );
        assert!(TaskTitle::parse(" ").is_err());
        assert!(TaskTitle::parse(&"x".repeat(200)).is_ok());
        assert!(TaskTitle::parse(&"x".repeat(201)).is_err());
        assert!(TaskTitle::parse("line\nbreak").is_err());
    }

    #[test]
    fn searches_are_trimmed_lowercased_and_bounded() {
        assert_eq!(
            TaskSearch::parse(" Login WEB-1 ").map(|search| search.map(|search| search.0)),
            Ok(Some("login web-1".into()))
        );
        assert_eq!(TaskSearch::parse("   "), Ok(None));
        assert!(TaskSearch::parse(&"x".repeat(201)).is_err());
    }

    #[test]
    fn descriptions_allow_markdown_and_treat_blank_as_none() {
        assert_eq!(TaskDescription::parse("  \n"), Ok(None));
        assert!(TaskDescription::parse("# Title\n\n- item\n\t- nested").is_ok());
        assert!(TaskDescription::parse(&"x".repeat(20_001)).is_err());
    }

    #[test]
    fn dates_are_strict_calendar_dates() {
        let date = parse_date("2026-02-28").unwrap();
        assert_eq!(format_date(date), "2026-02-28");
        for invalid in [
            "2026-02-29",
            "2026-2-28",
            "26-02-28",
            "2026-13-01",
            "2026-02-28T00:00",
            "",
        ] {
            assert!(parse_date(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn task_keys_split_into_group_key_and_number() {
        let (group_key, number) = parse_task_key("web-142").unwrap();
        assert_eq!((group_key.as_str(), number), ("WEB", 142));
        for invalid in [
            "WEB",
            "WEB-",
            "WEB-0",
            "WEB-012",
            "WEB-1x",
            "1WEB-1",
            "WEB-99999999999",
        ] {
            assert!(parse_task_key(invalid).is_none(), "{invalid}");
        }
    }
}
