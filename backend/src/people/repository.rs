//! People queries.

use serde_json::Value;
use sqlx::PgExecutor;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use serde::{Deserialize, Serialize};

use crate::{tasks::model::ActivityKind, users::model::Role};

/// Cached briefly in Redis (see `presence::directory`), hence serializable.
#[derive(Serialize, Deserialize)]
pub struct PresenceRow {
    pub user_id: Uuid,
    pub display_name: String,
    pub status_emoji: Option<String>,
    pub status_text: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub status_expires_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_seen_at: Option<OffsetDateTime>,
}

pub struct ProfileRow {
    pub user_id: Uuid,
    pub display_name: String,
    pub email: String,
    pub role: Role,
    pub account_status: String,
    pub description: Option<String>,
    pub time_zone: Option<String>,
    pub status_emoji: Option<String>,
    pub status_text: Option<String>,
    pub status_expires_at: Option<OffsetDateTime>,
    pub last_seen_at: Option<OffsetDateTime>,
    pub open_tasks: i64,
    pub comments: i64,
}

pub struct ActivityRow {
    pub id: Uuid,
    pub kind: ActivityKind,
    pub occurred_at: OffsetDateTime,
    pub details: Value,
    pub task_id: Uuid,
    pub task_key: String,
    pub task_title: String,
    pub is_subtask: bool,
    pub list_name: String,
    pub space_name: String,
    pub from_status_name: Option<String>,
    pub from_status_color: Option<String>,
    pub to_status_name: Option<String>,
    pub to_status_color: Option<String>,
    pub person_name: Option<String>,
}

pub struct TaskRow {
    pub id: Uuid,
    pub key: String,
    pub title: String,
    pub workspace_id: Uuid,
    pub space_name: String,
    pub list_name: String,
    pub status_name: String,
    pub status_color: String,
    pub status_category: String,
    pub due_date: Option<Date>,
}

pub struct CommentRow {
    pub id: Uuid,
    pub body: String,
    pub created_at: OffsetDateTime,
    pub task_id: Uuid,
    pub task_key: String,
    pub task_title: String,
    pub list_name: String,
    pub space_name: String,
}

pub async fn presence(ex: impl PgExecutor<'_>) -> Result<Vec<PresenceRow>, sqlx::Error> {
    sqlx::query_file_as!(PresenceRow, "queries/people/presence.sql")
        .fetch_all(ex)
        .await
}

pub async fn profile(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    sees_all: bool,
    viewer: Uuid,
) -> Result<Option<ProfileRow>, sqlx::Error> {
    sqlx::query_file_as!(
        ProfileRow,
        "queries/people/profile.sql",
        user_id,
        sees_all,
        viewer
    )
    .fetch_optional(ex)
    .await
}

pub async fn activity(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    limit: i64,
    sees_all: bool,
    viewer: Uuid,
    before: Option<Uuid>,
) -> Result<Vec<ActivityRow>, sqlx::Error> {
    sqlx::query_file_as!(
        ActivityRow,
        "queries/people/activity.sql",
        user_id,
        limit,
        sees_all,
        viewer,
        before
    )
    .fetch_all(ex)
    .await
}

pub async fn tasks(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    sees_all: bool,
    viewer: Uuid,
) -> Result<Vec<TaskRow>, sqlx::Error> {
    sqlx::query_file_as!(
        TaskRow,
        "queries/people/tasks.sql",
        user_id,
        sees_all,
        viewer
    )
    .fetch_all(ex)
    .await
}

pub async fn comments(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    sees_all: bool,
    viewer: Uuid,
) -> Result<Vec<CommentRow>, sqlx::Error> {
    sqlx::query_file_as!(
        CommentRow,
        "queries/people/comments.sql",
        user_id,
        sees_all,
        viewer
    )
    .fetch_all(ex)
    .await
}

pub async fn set_status(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    emoji: Option<&str>,
    text: Option<&str>,
    expires_at: Option<OffsetDateTime>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/people/set_status.sql",
        user_id,
        emoji,
        text,
        expires_at
    )
    .execute(ex)
    .await
    .map(|_| ())
}

pub async fn update_profile(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    description: Option<Option<&str>>,
    time_zone: Option<Option<&str>>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/people/update_profile.sql",
        user_id,
        description.is_some(),
        description.flatten(),
        time_zone.is_some(),
        time_zone.flatten()
    )
    .execute(ex)
    .await
    .map(|_| ())
}

pub async fn heartbeat(
    ex: impl PgExecutor<'_>,
    user_id: Uuid,
    time_zone: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/people/heartbeat.sql", user_id, time_zone)
        .execute(ex)
        .await
        .map(|_| ())
}
