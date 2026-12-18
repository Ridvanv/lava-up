//! A validated comment body and the mentions written in it.

use std::collections::HashSet;

use uuid::Uuid;

const MAX_BODY_CHARS: usize = 10_000;
/// More mentions than this in one comment are ignored (it is spam, not a
/// conversation).
const MAX_MENTIONS: usize = 50;

/// Markdown, 1 to 10,000 characters after trimming; line breaks and tabs
/// allowed. Mentions are written `<@user-id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentBody(String);

impl CommentBody {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let text = raw.trim();
        if !(1..=MAX_BODY_CHARS).contains(&text.chars().count()) {
            return Err(format!("must be between 1 and {MAX_BODY_CHARS} characters"));
        }
        let allowed = |character: char| !character.is_control() || matches!(character, '\n' | '\t');
        if !text.chars().all(allowed) {
            return Err("must not contain control characters".into());
        }
        Ok(Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The distinct users mentioned as `<@user-id>`, in order of first
    /// mention, at most 50. Anything else that looks like a mention is text.
    pub fn mentioned_user_ids(&self) -> Vec<Uuid> {
        let mut seen = HashSet::new();
        self.0
            .split("<@")
            .skip(1)
            .filter_map(|rest| rest.split_once('>'))
            .filter_map(|(candidate, _)| Uuid::parse_str(candidate).ok())
            .filter(|id| seen.insert(*id))
            .take(MAX_MENTIONS)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_are_trimmed_and_bounded() {
        assert_eq!(
            CommentBody::parse("  Looks good\n- ship it ").map(|body| body.0),
            Ok("Looks good\n- ship it".into())
        );
        assert!(CommentBody::parse("   ").is_err());
        assert!(CommentBody::parse(&"x".repeat(10_001)).is_err());
        assert!(CommentBody::parse("bell \u{7}").is_err());
    }

    #[test]
    fn mentions_are_distinct_user_ids_in_angle_brackets() {
        let ana = Uuid::now_v7();
        let bo = Uuid::now_v7();
        let body = CommentBody::parse(&format!(
            "<@{ana}> and <@{bo}>, also <@{ana}>; not <@nobody> or @{bo} or <@{bo}"
        ))
        .unwrap();
        assert_eq!(body.mentioned_user_ids(), vec![ana, bo]);
    }
}
