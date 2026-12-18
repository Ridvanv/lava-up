//! Validated checklist values. Constructing one guarantees the value is valid.

use crate::validation::single_line_text;

const MAX_NAME_CHARS: usize = 100;
const MAX_TEXT_CHARS: usize = 500;

/// 1 to 100 characters after trimming, no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecklistName(String);

impl ChecklistName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_NAME_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 1 to 500 characters after trimming, no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemText(String);

impl ItemText {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_TEXT_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::validation::is_complete_order;

    #[test]
    fn names_and_texts_are_trimmed_and_bounded() {
        assert_eq!(
            ChecklistName::parse(" Release ").map(|name| name.0),
            Ok("Release".into())
        );
        assert!(ChecklistName::parse(&"x".repeat(101)).is_err());
        assert!(ItemText::parse(&"x".repeat(500)).is_ok());
        assert!(ItemText::parse(&"x".repeat(501)).is_err());
        assert!(ItemText::parse("two\nlines").is_err());
    }

    #[test]
    fn an_order_names_every_id_once() {
        let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
        assert!(is_complete_order(&[first, second], &[second, first]));
        assert!(!is_complete_order(&[first, second], &[second]));
        assert!(!is_complete_order(&[first, second], &[second, second]));
        assert!(!is_complete_order(&[first], &[second]));
    }
}
