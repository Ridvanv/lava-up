//! Validated tag values. Constructing one guarantees the value is valid.

use crate::validation::{hex_color, single_line_text};

const MAX_NAME_CHARS: usize = 30;

/// 1 to 30 characters after trimming, no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagName(String);

impl TagName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_NAME_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// `#rrggbb`, stored lowercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagColor(String);

impl TagColor {
    pub fn parse(raw: &str) -> Result<Self, String> {
        hex_color(raw).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A name search for tag pickers: up to 30 characters, matched anywhere in
/// the name, ignoring case. Returns the lowercase text to look for, or
/// `Ok(None)` for a blank search.
pub fn parse_search(raw: &str) -> Result<Option<String>, String> {
    let search = raw.trim();
    if search.is_empty() {
        return Ok(None);
    }
    if search.chars().count() > MAX_NAME_CHARS {
        return Err(format!("must be at most {MAX_NAME_CHARS} characters"));
    }
    Ok(Some(search.to_lowercase()))
}

/// Whether a tag name matches a search from [`parse_search`].
pub fn matches_search(name: &str, search: &str) -> bool {
    name.to_lowercase().contains(search)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_at_most_thirty_characters() {
        assert_eq!(
            TagName::parse("  Bug ").map(|name| name.0),
            Ok("Bug".into())
        );
        assert!(TagName::parse(&"x".repeat(30)).is_ok());
        assert!(TagName::parse(&"x".repeat(31)).is_err());
        assert!(TagName::parse("").is_err());
        assert_eq!(
            TagColor::parse("#ABCDEF").map(|color| color.0),
            Ok("#abcdef".into())
        );
        assert!(TagColor::parse("red").is_err());
    }

    #[test]
    fn searches_ignore_case_and_match_anywhere() {
        assert_eq!(parse_search("  "), Ok(None));
        let search = parse_search(" END ").unwrap().unwrap();
        assert!(matches_search("Backend", &search));
        assert!(matches_search("Frontend work", &search));
        assert!(!matches_search("Bug", &search));
        // Characters that are wildcards in SQL are plain text here.
        let percent = parse_search("100%").unwrap().unwrap();
        assert!(matches_search("100% done", &percent));
        assert!(!matches_search("1000 done", &percent));
        assert!(parse_search(&"x".repeat(31)).is_err());
    }
}
