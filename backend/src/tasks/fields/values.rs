//! Validated field and option values. Constructing one guarantees the value
//! is valid. Field values on tasks are in `value`.

use crate::validation::{hex_color, single_line_text};

const MAX_NAME_CHARS: usize = 50;
/// Color of an option created without one.
pub const DEFAULT_OPTION_COLOR: &str = "#6b7280";

/// A field or option name: 1 to 50 characters after trimming, no control
/// characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldName(String);

impl FieldName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_NAME_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// `#rrggbb`, stored lowercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionColor(String);

impl OptionColor {
    pub fn parse(raw: &str) -> Result<Self, String> {
        hex_color(raw).map(Self)
    }

    pub fn default_color() -> Self {
        Self(DEFAULT_OPTION_COLOR.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A new option of a dropdown or labels field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewOption {
    pub name: FieldName,
    pub color: OptionColor,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_bounded_and_colors_lowercased() {
        assert_eq!(
            FieldName::parse(" Story points ").map(|name| name.0),
            Ok("Story points".into())
        );
        assert!(FieldName::parse(&"x".repeat(51)).is_err());
        assert_eq!(
            OptionColor::parse("#ABCDEF").map(|color| color.0),
            Ok("#abcdef".into())
        );
        assert!(OptionColor::parse("red").is_err());
    }
}
