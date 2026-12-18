//! Validated doc values. Constructing one guarantees the value is valid.

use crate::validation::single_line_text;

/// Pages nest at most this many levels below the top (0 to 4: five levels).
pub const DEPTH_LIMIT: i32 = 4;
const MAX_NAME_CHARS: usize = 100;
const MAX_TITLE_CHARS: usize = 200;
const MAX_BODY_CHARS: usize = 200_000;
/// Distinct tasks one page may link to: keeps the link check and the backlinks bounded.
pub const MAX_TASK_LINKS: usize = 100;

/// A doc's name: 1 to 100 characters on one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocName(String);

impl DocName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_NAME_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A page's title: 1 to 200 characters on one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageTitle(String);

impl PageTitle {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_TITLE_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A page's Markdown source: up to 200,000 characters, line breaks and tabs
/// allowed. Blank is allowed (an empty page). The references and the raw HTML
/// rule are checked by the Markdown module, not here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageBody(String);

impl PageBody {
    pub fn parse(raw: &str) -> Result<Self, String> {
        if raw.chars().count() > MAX_BODY_CHARS {
            return Err(format!("must be at most {MAX_BODY_CHARS} characters"));
        }
        let allowed = |c: char| !c.is_control() || matches!(c, '\n' | '\r' | '\t');
        if !raw.chars().all(allowed) {
            return Err("must not contain control characters".into());
        }
        Ok(Self(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
