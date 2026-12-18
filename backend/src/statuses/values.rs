//! Validated status values. Constructing one guarantees the value is valid.

use crate::validation::{hex_color, single_line_text};

const MAX_NAME_CHARS: usize = 50;

/// 1 to 50 characters after trimming, no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusName(String);

impl StatusName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_NAME_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A hex color, `#rrggbb`. Uppercase input is accepted and stored lowercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusColor(String);

impl StatusColor {
    pub fn parse(raw: &str) -> Result<Self, String> {
        hex_color(raw).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_at_most_fifty_characters() {
        assert_eq!(
            StatusName::parse(" In Review ").map(|name| name.0),
            Ok("In Review".into())
        );
        assert!(StatusName::parse(&"x".repeat(50)).is_ok());
        assert!(StatusName::parse(&"x".repeat(51)).is_err());
        assert!(StatusName::parse("  ").is_err());
        assert!(StatusName::parse("new\nline").is_err());
    }

    #[test]
    fn colors_are_six_digit_hex_and_normalized_to_lowercase() {
        assert_eq!(
            StatusColor::parse(" #3B82F6 ").map(|color| color.0),
            Ok("#3b82f6".into())
        );
        for invalid in [
            "3b82f6",
            "#3b82f",
            "#3b82f6ff",
            "#gggggg",
            "#fff",
            "",
            "#ß2f6a",
        ] {
            assert!(StatusColor::parse(invalid).is_err(), "{invalid}");
        }
    }
}
