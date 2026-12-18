//! What the workspace settings service works with.

use serde::Serialize;
use utoipa::ToSchema;

/// Where an effective integration value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SettingSource {
    /// Saved from the settings page (stored encrypted when secret).
    Workspace,
    /// A server environment variable; the settings page can override it.
    Environment,
}

/// Default workspace profile until an admin saves one.
pub const DEFAULT_NAME: &str = "Lava Up Workspace";
pub const DEFAULT_COLOR: &str = "#7655f6";

/// A GitHub owner or repository name: letters, digits, `-`, `_` and `.` (GitHub's own rules).
pub fn valid_repo_part(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value != "."
        && value != ".."
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// `#rrggbb`, lower-cased.
pub fn normalize_color(value: &str) -> Option<String> {
    let lower = value.trim().to_ascii_lowercase();
    let hex = lower.strip_prefix('#')?;
    (hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit())).then_some(lower)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_parts_follow_githubs_rules() {
        assert!(valid_repo_part("lava-up", 39));
        assert!(valid_repo_part("web.app_2", 100));
        assert!(!valid_repo_part("", 39));
        assert!(!valid_repo_part("..", 39));
        assert!(!valid_repo_part("a/b", 100));
        assert!(!valid_repo_part(&"a".repeat(40), 39));
    }

    #[test]
    fn colors_are_normalized() {
        assert_eq!(normalize_color(" #7655F6 ").as_deref(), Some("#7655f6"));
        assert_eq!(normalize_color("7655f6"), None);
        assert_eq!(normalize_color("#12345g"), None);
    }
}
