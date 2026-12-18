//! Validated group values. Constructing one guarantees the value is valid.

use crate::validation::{optional_multi_line_text, single_line_text};

const MAX_NAME_CHARS: usize = 100;
const MAX_DESCRIPTION_CHARS: usize = 1000;
const KEY_CHARS: std::ops::RangeInclusive<usize> = 2..=10;

/// 1 to 100 characters after trimming, no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupName(String);

impl GroupName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_NAME_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Up to 1,000 characters; line breaks and tabs allowed. Blank means "no description".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupDescription(String);

impl GroupDescription {
    /// `Ok(None)` for a blank description.
    pub fn parse(raw: &str) -> Result<Option<Self>, String> {
        Ok(optional_multi_line_text(raw, MAX_DESCRIPTION_CHARS)?.map(Self))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The prefix of a group's task keys (`WEB` in `WEB-142`): 2 to 10 letters
/// and digits, starting with a letter. Accepted in any case, stored uppercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupKey(String);

impl GroupKey {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let key = raw.trim().to_ascii_uppercase();
        let valid = KEY_CHARS.contains(&key.len())
            && key.starts_with(|character: char| character.is_ascii_uppercase())
            && key
                .chars()
                .all(|character| character.is_ascii_uppercase() || character.is_ascii_digit());
        if !valid {
            return Err("must be 2 to 10 letters and digits, starting with a letter".into());
        }
        Ok(Self(key))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_bounded() {
        assert_eq!(
            GroupName::parse("  Backend team ").map(|name| name.0),
            Ok("Backend team".into())
        );
        assert!(GroupName::parse("").is_err());
        assert!(GroupName::parse(&"x".repeat(100)).is_ok());
        assert!(GroupName::parse(&"x".repeat(101)).is_err());
        assert!(GroupName::parse("tab\tname").is_err());
    }

    #[test]
    fn descriptions_allow_line_breaks_and_treat_blank_as_none() {
        assert_eq!(GroupDescription::parse(" \n "), Ok(None));
        let description = GroupDescription::parse("Owns the API.\n\tAnd the database.").unwrap();
        assert_eq!(
            description.map(|description| description.0),
            Some("Owns the API.\n\tAnd the database.".into())
        );
        assert!(GroupDescription::parse(&"x".repeat(1001)).is_err());
        assert!(GroupDescription::parse("escape\u{001b}").is_err());
    }

    #[test]
    fn keys_are_uppercased_letters_and_digits_starting_with_a_letter() {
        assert_eq!(
            GroupKey::parse(" web2 ").map(|key| key.0),
            Ok("WEB2".into())
        );
        assert!(GroupKey::parse("AB").is_ok());
        assert!(GroupKey::parse("ABCDEFGHIJ").is_ok());
        for invalid in ["A", "ABCDEFGHIJK", "2WEB", "WE-B", "WÉB", ""] {
            assert!(GroupKey::parse(invalid).is_err(), "{invalid}");
        }
    }
}
