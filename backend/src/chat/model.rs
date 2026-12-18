//! Chat rows and the structured mentions a message carries.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, sqlx::Type, PartialEq, Eq)]
#[sqlx(type_name = "chat.channel_kind", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ChannelKind {
    /// A named channel for everyone, or for one space.
    Channel,
    /// A conversation between two people.
    Direct,
}

/// What a mention points at. Clients render each as a chip that links to it.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MentionKind {
    User,
    Task,
    Sprint,
    Doc,
    List,
    Github,
    Link,
}

/// One mention in a message. `ref` is the id of the user, task, sprint, doc or list, or the
/// URL of a GitHub branch, pull request or link.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Mention {
    pub kind: MentionKind,
    #[serde(rename = "ref")]
    #[schema(rename = "ref")]
    pub reference: String,
    pub label: String,
    /// The space the item is in, so clients can build its link.
    pub workspace_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct ChannelRow {
    pub id: Uuid,
    pub kind: ChannelKind,
    pub workspace_id: Option<Uuid>,
    pub name: Option<String>,
    pub topic: Option<String>,
    pub is_private: bool,
    pub created_by: Option<Uuid>,
    pub archived_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone)]
pub struct ChannelListRow {
    pub id: Uuid,
    pub kind: ChannelKind,
    pub workspace_id: Option<Uuid>,
    pub workspace_name: Option<String>,
    pub name: Option<String>,
    pub topic: Option<String>,
    pub is_private: bool,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub joined: bool,
    pub last_message_at: Option<OffsetDateTime>,
    pub unread_count: i64,
    pub direct_user_id: Option<Uuid>,
    pub direct_user_name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MessageRow {
    pub id: Uuid,
    pub channel_id: Uuid,
    pub author_id: Option<Uuid>,
    pub author_name: Option<String>,
    pub parent_id: Option<Uuid>,
    pub body: String,
    pub mentions: serde_json::Value,
    pub created_at: OffsetDateTime,
    pub edited_at: Option<OffsetDateTime>,
    pub deleted_at: Option<OffsetDateTime>,
    pub is_system: bool,
    pub reply_count: i64,
    pub last_reply_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone)]
pub struct MemberRow {
    pub user_id: Uuid,
    pub display_name: String,
    pub joined_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct MentionRow {
    pub kind: String,
    pub reference: String,
    pub label: String,
    pub detail: Option<String>,
    pub workspace_id: Option<Uuid>,
}
