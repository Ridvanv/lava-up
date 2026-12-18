//! Bodies of the chat endpoints.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::model::{ChannelKind, ChannelListRow, MemberRow, Mention, MentionKind, MessageRow};
use crate::error::{AppError, AppResult};

#[derive(Serialize, ToSchema)]
pub struct ChannelResponse {
    pub id: Uuid,
    pub kind: ChannelKind,
    /// The space the channel belongs to; `null` for everyone, and for direct messages.
    pub workspace_id: Option<Uuid>,
    pub workspace_name: Option<String>,
    /// The channel name; for a direct message, the other person's name.
    pub name: String,
    pub topic: Option<String>,
    pub is_private: bool,
    /// Whether the caller has joined (direct and private channels: always).
    pub joined: bool,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_message_at: Option<OffsetDateTime>,
    /// Messages from others since the caller last read the channel.
    pub unread_count: i64,
    /// The other person in a direct message.
    pub direct_user_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<ChannelListRow> for ChannelResponse {
    fn from(row: ChannelListRow) -> Self {
        Self {
            id: row.id,
            kind: row.kind,
            workspace_id: row.workspace_id,
            workspace_name: row.workspace_name,
            name: row.name.or(row.direct_user_name).unwrap_or_default(),
            topic: row.topic,
            is_private: row.is_private,
            joined: row.joined,
            last_message_at: row.last_message_at,
            unread_count: row.unread_count,
            direct_user_id: row.direct_user_id,
            created_by: row.created_by,
            created_at: row.created_at,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateChannelRequest {
    #[schema(example = "release-train")]
    pub name: String,
    pub topic: Option<String>,
    /// A space the channel belongs to; leave out for a channel for everyone.
    pub workspace_id: Option<Uuid>,
    /// Only invited members can see a private channel.
    #[serde(default)]
    pub is_private: bool,
    /// People to add right away (the creator is always added).
    #[serde(default)]
    pub member_ids: Vec<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateChannelRequest {
    pub name: String,
    pub topic: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DirectChannelRequest {
    pub user_id: Uuid,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AddChannelMemberRequest {
    pub user_id: Uuid,
}

#[derive(Serialize, ToSchema)]
pub struct ChannelMemberResponse {
    pub user_id: Uuid,
    pub display_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub joined_at: OffsetDateTime,
}

impl From<MemberRow> for ChannelMemberResponse {
    fn from(row: MemberRow) -> Self {
        Self {
            user_id: row.user_id,
            display_name: row.display_name,
            joined_at: row.joined_at,
        }
    }
}

/// Someone you can message.
#[derive(Serialize, ToSchema)]
pub struct ChatPersonResponse {
    pub user_id: Uuid,
    pub display_name: String,
}

#[derive(Serialize, ToSchema)]
pub struct ChatMessageResponse {
    pub id: Uuid,
    pub channel_id: Uuid,
    pub author_id: Option<Uuid>,
    pub author_name: Option<String>,
    /// The message this replies to in a thread.
    pub parent_id: Option<Uuid>,
    /// Empty once deleted.
    pub body: String,
    pub mentions: Vec<Mention>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub edited_at: Option<OffsetDateTime>,
    pub deleted: bool,
    /// Written by Lava Up itself (a welcome message, a generated document), not by a person.
    pub is_system: bool,
    pub reply_count: i64,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_reply_at: Option<OffsetDateTime>,
}

impl From<MessageRow> for ChatMessageResponse {
    fn from(row: MessageRow) -> Self {
        Self {
            id: row.id,
            channel_id: row.channel_id,
            author_id: row.author_id,
            author_name: row.author_name,
            parent_id: row.parent_id,
            body: row.body,
            mentions: serde_json::from_value(row.mentions).unwrap_or_default(),
            created_at: row.created_at,
            edited_at: row.edited_at,
            deleted: row.deleted_at.is_some(),
            is_system: row.is_system,
            reply_count: row.reply_count,
            last_reply_at: row.last_reply_at,
        }
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct MessagesQuery {
    /// Only messages older than this message id (for loading history).
    pub before: Option<Uuid>,
    /// A thread: the replies to this message, instead of the channel.
    pub parent_id: Option<Uuid>,
    /// 1 to 100; default 50.
    pub limit: Option<i64>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PostMessageRequest {
    pub body: String,
    #[serde(default)]
    pub mentions: Vec<Mention>,
    /// Reply in the thread of this message.
    pub parent_id: Option<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EditMessageRequest {
    pub body: String,
    #[serde(default)]
    pub mentions: Vec<Mention>,
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct MentionsQuery {
    /// Text to search names, titles and keys for.
    pub q: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct MentionResultResponse {
    pub kind: MentionKind,
    #[serde(rename = "ref")]
    #[schema(rename = "ref")]
    pub reference: String,
    pub label: String,
    pub detail: Option<String>,
    pub workspace_id: Option<Uuid>,
}

pub fn clean_name(name: &str) -> AppResult<String> {
    let name = name
        .trim()
        .trim_start_matches('#')
        .trim()
        .to_lowercase()
        .replace(' ', "-");
    if name.is_empty() || name.chars().count() > 80 {
        return Err(AppError::field("name", "must be 1 to 80 characters"));
    }
    Ok(name)
}

pub fn clean_topic(topic: Option<String>) -> AppResult<Option<String>> {
    let topic = topic
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    if topic
        .as_ref()
        .is_some_and(|value| value.chars().count() > 250)
    {
        return Err(AppError::field("topic", "must be at most 250 characters"));
    }
    Ok(topic)
}

pub fn clean_body(body: &str) -> AppResult<String> {
    let body = body.trim();
    if body.is_empty() || body.chars().count() > 8000 {
        return Err(AppError::field("body", "must be 1 to 8000 characters"));
    }
    Ok(body.to_owned())
}

pub fn clean_mentions(mentions: Vec<Mention>) -> AppResult<serde_json::Value> {
    if mentions.len() > 50 {
        return Err(AppError::field("mentions", "at most 50 mentions"));
    }
    for mention in &mentions {
        let bad_ref = mention.reference.is_empty() || mention.reference.len() > 500;
        let bad_label = mention.label.trim().is_empty() || mention.label.chars().count() > 200;
        let needs_url = matches!(mention.kind, MentionKind::Link | MentionKind::Github);
        let bad_url = needs_url
            && !(mention.reference.starts_with("https://")
                || mention.reference.starts_with("http://"));
        let bad_id = !needs_url && Uuid::parse_str(&mention.reference).is_err();
        if bad_ref || bad_label || bad_url || bad_id {
            return Err(AppError::field(
                "mentions",
                "each mention needs a valid ref and label",
            ));
        }
    }
    serde_json::to_value(mentions).map_err(|error| AppError::Internal(error.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mention(kind: MentionKind, reference: &str) -> Mention {
        Mention {
            kind,
            reference: reference.into(),
            label: "x".into(),
            workspace_id: None,
        }
    }

    #[test]
    fn names_are_slugged() {
        assert_eq!(clean_name(" #Release Train ").unwrap(), "release-train");
        assert!(clean_name("  ").is_err());
    }

    #[test]
    fn mentions_are_checked() {
        let id = Uuid::now_v7().to_string();
        assert!(clean_mentions(vec![mention(MentionKind::Task, &id)]).is_ok());
        assert!(clean_mentions(vec![mention(MentionKind::Task, "nope")]).is_err());
        assert!(clean_mentions(vec![mention(MentionKind::Link, "https://a.dev")]).is_ok());
        assert!(clean_mentions(vec![mention(MentionKind::Github, "javascript:x")]).is_err());
    }
}
