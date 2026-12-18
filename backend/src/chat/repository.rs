//! Chat queries.

use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{ChannelKind, ChannelListRow, ChannelRow, MemberRow, MentionRow, MessageRow};

pub async fn channels(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Vec<ChannelListRow>, sqlx::Error> {
    sqlx::query_file_as!(
        ChannelListRow,
        "queries/chat/channels.sql",
        user_id,
        sees_all
    )
    .fetch_all(ex)
    .await
}

pub async fn can_view(
    ex: impl PgExecutor<'_>,
    channel_id: Uuid,
    user_id: Uuid,
    sees_all: bool,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/chat/can_view.sql", channel_id, user_id, sees_all)
        .fetch_one(ex)
        .await
}

pub async fn recipients(
    ex: impl PgExecutor<'_>,
    channel_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/chat/recipients.sql", channel_id)
        .fetch_all(ex)
        .await
}

pub async fn find_channel(
    ex: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<ChannelRow>, sqlx::Error> {
    sqlx::query_file_as!(ChannelRow, "queries/chat/find_channel.sql", id)
        .fetch_optional(ex)
        .await
}

pub async fn find_direct(ex: impl PgExecutor<'_>, key: &str) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/chat/find_direct.sql", key)
        .fetch_optional(ex)
        .await
}

pub struct NewChannel<'a> {
    pub id: Uuid,
    pub kind: ChannelKind,
    pub workspace_id: Option<Uuid>,
    pub name: Option<&'a str>,
    pub topic: Option<&'a str>,
    pub is_private: bool,
    pub direct_key: Option<&'a str>,
    pub created_by: Uuid,
}

pub async fn insert_channel(
    ex: impl PgExecutor<'_>,
    new: NewChannel<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/chat/insert_channel.sql",
        new.id,
        new.kind as ChannelKind,
        new.workspace_id,
        new.name,
        new.topic,
        new.is_private,
        new.direct_key,
        new.created_by
    )
    .execute(ex)
    .await
    .map(|_| ())
}

pub async fn update_channel(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    name: &str,
    topic: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/chat/update_channel.sql", id, name, topic)
        .execute(ex)
        .await
        .map(|_| ())
}

pub async fn archive_channel(ex: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/chat/archive_channel.sql", id)
        .execute(ex)
        .await
        .map(|_| ())
}

pub async fn name_taken(
    ex: impl PgExecutor<'_>,
    workspace_id: Option<Uuid>,
    name: &str,
    except: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/chat/name_taken.sql", workspace_id, name, except)
        .fetch_one(ex)
        .await
}

pub async fn add_member(
    ex: impl PgExecutor<'_>,
    channel_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file!("queries/chat/upsert_member.sql", channel_id, user_id)
        .execute(ex)
        .await
        .map(|done| done.rows_affected() > 0)
}

pub async fn remove_member(
    ex: impl PgExecutor<'_>,
    channel_id: Uuid,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/chat/remove_member.sql", channel_id, user_id)
        .execute(ex)
        .await
        .map(|_| ())
}

pub async fn members(
    ex: impl PgExecutor<'_>,
    channel_id: Uuid,
) -> Result<Vec<MemberRow>, sqlx::Error> {
    sqlx::query_file_as!(MemberRow, "queries/chat/members.sql", channel_id)
        .fetch_all(ex)
        .await
}

pub async fn mark_read(
    ex: impl PgExecutor<'_>,
    channel_id: Uuid,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/chat/mark_read.sql", channel_id, user_id)
        .execute(ex)
        .await
        .map(|_| ())
}

pub async fn messages(
    ex: impl PgExecutor<'_>,
    channel_id: Uuid,
    parent_id: Option<Uuid>,
    before: Option<Uuid>,
    limit: i64,
) -> Result<Vec<MessageRow>, sqlx::Error> {
    sqlx::query_file_as!(
        MessageRow,
        "queries/chat/messages.sql",
        channel_id,
        parent_id,
        before,
        limit
    )
    .fetch_all(ex)
    .await
}

pub async fn find_message(
    ex: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<MessageRow>, sqlx::Error> {
    sqlx::query_file_as!(MessageRow, "queries/chat/find_message.sql", id)
        .fetch_optional(ex)
        .await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_message(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    channel_id: Uuid,
    author_id: Uuid,
    parent_id: Option<Uuid>,
    body: &str,
    mentions: &serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/chat/insert_message.sql",
        id,
        channel_id,
        author_id,
        parent_id,
        body,
        mentions
    )
    .execute(ex)
    .await
    .map(|_| ())
}

/// The channel created with a space, if it still exists.
pub async fn space_channel(
    ex: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/chat/space_channel.sql", workspace_id)
        .fetch_optional(ex)
        .await
}

/// A message from Lava Up itself: no author.
pub async fn insert_system_message(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    channel_id: Uuid,
    body: &str,
    mentions: &serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/chat/insert_system_message.sql",
        id,
        channel_id,
        body,
        mentions
    )
    .execute(ex)
    .await
    .map(|_| ())
}

pub async fn update_message(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    body: &str,
    mentions: &serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/chat/update_message.sql", id, body, mentions)
        .execute(ex)
        .await
        .map(|_| ())
}

pub async fn delete_message(ex: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/chat/delete_message.sql", id)
        .execute(ex)
        .await
        .map(|_| ())
}

pub async fn people(
    ex: impl PgExecutor<'_>,
) -> Result<Vec<super::dto::ChatPersonResponse>, sqlx::Error> {
    sqlx::query_file_as!(super::dto::ChatPersonResponse, "queries/chat/people.sql")
        .fetch_all(ex)
        .await
}

pub async fn mentions(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    sees_all: bool,
    pattern: &str,
    limit: i64,
) -> Result<Vec<MentionRow>, sqlx::Error> {
    sqlx::query_file_as!(
        MentionRow,
        "queries/chat/mentions.sql",
        user_id,
        sees_all,
        pattern,
        limit
    )
    .fetch_all(ex)
    .await
}
