//! Validated workspace values. Constructing one guarantees the value is valid.

use crate::validation::{optional_multi_line_text, single_line_text};

const MAX_NAME_CHARS: usize = 100;
const MAX_DESCRIPTION_CHARS: usize = 1000;

/// 1 to 100 characters after trimming, no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceName(String);

impl WorkspaceName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_NAME_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

const MAX_TIME_ZONE_CHARS: usize = 64;

/// An IANA time zone name such as `Europe/Berlin`, 1 to 64 characters. The
/// service checks that the database knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeZoneName(String);

impl TimeZoneName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, MAX_TIME_ZONE_CHARS).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Up to 1,000 characters; line breaks and tabs allowed. Blank means "no description".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceDescription(String);

impl WorkspaceDescription {
    /// `Ok(None)` for a blank description.
    pub fn parse(raw: &str) -> Result<Option<Self>, String> {
        Ok(optional_multi_line_text(raw, MAX_DESCRIPTION_CHARS)?.map(Self))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Most values a point scale may have.
const MAX_POINT_VALUES: usize = 20;
/// The largest story point value.
const MAX_POINTS: i32 = 100;

/// A workspace's story point scale: 1 to 20 distinct values from 0 to 100,
/// kept ascending (any input order is accepted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointScale(Vec<i32>);

impl PointScale {
    pub fn parse(mut values: Vec<i32>) -> Result<Self, String> {
        if !(1..=MAX_POINT_VALUES).contains(&values.len()) {
            return Err(format!("must have 1 to {MAX_POINT_VALUES} values"));
        }
        if values.iter().any(|value| !(0..=MAX_POINTS).contains(value)) {
            return Err(format!("values must be from 0 to {MAX_POINTS}"));
        }
        values.sort_unstable();
        if values.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err("must not repeat a value".into());
        }
        Ok(Self(values))
    }

    pub fn values(&self) -> &[i32] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_scales_are_sorted_distinct_and_bounded() {
        assert_eq!(
            PointScale::parse(vec![8, 1, 3]).map(|scale| scale.0),
            Ok(vec![1, 3, 8])
        );
        assert!(PointScale::parse(vec![0]).is_ok());
        assert!(PointScale::parse(vec![]).is_err());
        assert!(PointScale::parse(vec![1, 1]).is_err());
        assert!(PointScale::parse(vec![101]).is_err());
        assert!(PointScale::parse((0..21).collect()).is_err());
    }

    #[test]
    fn names_are_trimmed_and_bounded() {
        assert_eq!(
            WorkspaceName::parse("  Engineering ").map(|name| name.0),
            Ok("Engineering".into())
        );
        assert!(WorkspaceName::parse("   ").is_err());
        assert!(WorkspaceName::parse(&"x".repeat(101)).is_err());
        assert!(WorkspaceName::parse("bad\u{0007}name").is_err());
    }

    #[test]
    fn descriptions_allow_line_breaks_and_treat_blank_as_none() {
        assert_eq!(WorkspaceDescription::parse("  "), Ok(None));
        let multi_line = WorkspaceDescription::parse("line one\nline two").unwrap();
        assert_eq!(
            multi_line.map(|description| description.0),
            Some("line one\nline two".into())
        );
        assert!(WorkspaceDescription::parse(&"x".repeat(1001)).is_err());
        assert!(WorkspaceDescription::parse("bell\u{0007}").is_err());
    }
}
