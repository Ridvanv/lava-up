//! Bodies of the people endpoints.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    presence::seen,
    repository::{ActivityRow, CommentRow, PresenceRow, ProfileRow, TaskRow},
};
use crate::{
    error::{AppError, AppResult},
    http::extract::present,
    tasks::{model::ActivityKind, values::format_date},
    users::model::Role,
};

/// Seen within this many seconds counts as online.
/// A status anyone can see: an emoji and/or a short text, until `expires_at` if set.
#[derive(Serialize, ToSchema)]
pub struct UserStatusResponse {
    pub emoji: Option<String>,
    pub text: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub expires_at: Option<OffsetDateTime>,
}

fn status(
    emoji: Option<String>,
    text: Option<String>,
    expires_at: Option<OffsetDateTime>,
) -> Option<UserStatusResponse> {
    // The directory is cached for a few seconds, so a status may expire after it was read.
    if expires_at.is_some_and(|until| until <= OffsetDateTime::now_utc()) {
        return None;
    }
    (emoji.is_some() || text.is_some()).then_some(UserStatusResponse {
        emoji,
        text,
        expires_at,
    })
}

/// One person's status and whether they are online, for avatars and chat.
#[derive(Serialize, ToSchema)]
pub struct PresenceResponse {
    pub user_id: Uuid,
    pub display_name: String,
    pub status: Option<UserStatusResponse>,
    pub online: bool,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_seen_at: Option<OffsetDateTime>,
}

impl PresenceResponse {
    /// `live` is the person's last heartbeat from Redis, if they are online there.
    pub fn from_row(row: PresenceRow, live: Option<OffsetDateTime>) -> Self {
        let (online, last_seen_at) = seen(row.last_seen_at, live);
        Self {
            user_id: row.user_id,
            display_name: row.display_name,
            status: status(row.status_emoji, row.status_text, row.status_expires_at),
            online,
            last_seen_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ProfileResponse {
    pub user_id: Uuid,
    pub display_name: String,
    /// Shown to the person themselves and to holders of `users.view`.
    pub email: Option<String>,
    pub role: Role,
    /// `active`, `invited` or `deactivated`.
    pub account_status: String,
    pub description: Option<String>,
    /// IANA time zone, e.g. `Europe/Amsterdam`; learned from the app when not set.
    pub time_zone: Option<String>,
    pub status: Option<UserStatusResponse>,
    pub online: bool,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_seen_at: Option<OffsetDateTime>,
    /// Open tasks assigned to them that the caller can see.
    pub open_tasks: i64,
    /// Their task comments the caller can see.
    pub comments: i64,
}

impl ProfileResponse {
    pub fn from_row(row: ProfileRow, show_email: bool, live: Option<OffsetDateTime>) -> Self {
        let (online, last_seen_at) = seen(row.last_seen_at, live);
        Self {
            user_id: row.user_id,
            display_name: row.display_name,
            email: show_email.then_some(row.email),
            role: row.role,
            account_status: row.account_status,
            description: row.description,
            time_zone: row.time_zone,
            status: status(row.status_emoji, row.status_text, row.status_expires_at),
            online,
            last_seen_at,
            open_tasks: row.open_tasks,
            comments: row.comments,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ProfileTaskRef {
    pub id: Uuid,
    pub key: String,
    pub title: String,
    pub is_subtask: bool,
    pub list_name: String,
    pub space_name: String,
}

/// One change the person made. `details` holds what the task activity holds, plus
/// `from_status`/`to_status` (`{name, color}`) and `person_name` when they apply.
#[derive(Serialize, ToSchema)]
pub struct ProfileActivityResponse {
    pub id: Uuid,
    pub kind: ActivityKind,
    #[serde(with = "time::serde::rfc3339")]
    pub occurred_at: OffsetDateTime,
    #[schema(value_type = Object)]
    pub details: Value,
    pub task: ProfileTaskRef,
}

impl From<ActivityRow> for ProfileActivityResponse {
    fn from(row: ActivityRow) -> Self {
        let mut details = row.details;
        if let Value::Object(map) = &mut details {
            if let Some(name) = row.from_status_name {
                map.insert(
                    "from_status".into(),
                    json!({ "name": name, "color": row.from_status_color }),
                );
            }
            if let Some(name) = row.to_status_name {
                map.insert(
                    "to_status".into(),
                    json!({ "name": name, "color": row.to_status_color }),
                );
            }
            if let Some(name) = row.person_name {
                map.insert("person_name".into(), json!(name));
            }
        }
        Self {
            id: row.id,
            kind: row.kind,
            occurred_at: row.occurred_at,
            details,
            task: ProfileTaskRef {
                id: row.task_id,
                key: row.task_key,
                title: row.task_title,
                is_subtask: row.is_subtask,
                list_name: row.list_name,
                space_name: row.space_name,
            },
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ProfileTaskResponse {
    pub id: Uuid,
    pub key: String,
    pub title: String,
    pub workspace_id: Uuid,
    pub space_name: String,
    pub list_name: String,
    pub status_name: String,
    pub status_color: String,
    pub status_category: String,
    /// `YYYY-MM-DD`.
    pub due_date: Option<String>,
}

impl From<TaskRow> for ProfileTaskResponse {
    fn from(row: TaskRow) -> Self {
        Self {
            id: row.id,
            key: row.key,
            title: row.title,
            workspace_id: row.workspace_id,
            space_name: row.space_name,
            list_name: row.list_name,
            status_name: row.status_name,
            status_color: row.status_color,
            status_category: row.status_category,
            due_date: row.due_date.map(format_date),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ProfileCommentResponse {
    pub id: Uuid,
    /// Markdown; mentions are `<@user-id>`.
    pub body: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub task: ProfileTaskRef,
}

impl From<CommentRow> for ProfileCommentResponse {
    fn from(row: CommentRow) -> Self {
        Self {
            id: row.id,
            body: row.body,
            created_at: row.created_at,
            task: ProfileTaskRef {
                id: row.task_id,
                key: row.task_key,
                title: row.task_title,
                is_subtask: false,
                list_name: row.list_name,
                space_name: row.space_name,
            },
        }
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ActivityQuery {
    /// 1 to 100; default 30.
    pub limit: Option<i64>,
    /// Entries older than this activity id.
    pub before: Option<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SetStatusRequest {
    /// One emoji (stored as text).
    pub emoji: Option<String>,
    /// Up to 100 characters.
    pub text: Option<String>,
    /// When the status clears itself (RFC 3339); `null` keeps it until cleared.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub expires_at: Option<OffsetDateTime>,
}

pub struct ValidStatus {
    pub emoji: Option<String>,
    pub text: Option<String>,
    pub expires_at: Option<OffsetDateTime>,
}

fn trimmed(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

impl SetStatusRequest {
    pub fn validate(self) -> AppResult<ValidStatus> {
        let emoji = trimmed(self.emoji);
        let text = trimmed(self.text);
        if emoji.is_none() && text.is_none() {
            return Err(AppError::field("text", "set an emoji or a text"));
        }
        if emoji
            .as_deref()
            .is_some_and(|emoji| emoji.chars().count() > 16)
        {
            return Err(AppError::field("emoji", "must be one emoji"));
        }
        if text
            .as_deref()
            .is_some_and(|text| text.chars().count() > 100)
        {
            return Err(AppError::field("text", "must be at most 100 characters"));
        }
        if let Some(at) = self.expires_at {
            let now = OffsetDateTime::now_utc();
            if at <= now || (at - now).whole_days() > 366 {
                return Err(AppError::field(
                    "expires_at",
                    "must be in the next 366 days",
                ));
            }
        }
        Ok(ValidStatus {
            emoji,
            text,
            expires_at: self.expires_at,
        })
    }
}

/// Only the fields sent change; `null` clears.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateProfileRequest {
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>)]
    pub description: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>)]
    pub time_zone: Option<Option<String>>,
}

pub fn valid_time_zone(zone: &str) -> bool {
    !zone.is_empty()
        && zone.len() <= 64
        && zone
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'_' | b'-' | b'+'))
        && !zone.starts_with('/')
        && !zone.contains("//")
}

/// A field to change (`Some`), set or cleared (`Some(None)`).
pub type Change = Option<Option<String>>;

impl UpdateProfileRequest {
    pub fn validate(self) -> AppResult<(Change, Change)> {
        let description = self.description.map(trimmed);
        if description
            .as_ref()
            .and_then(Option::as_deref)
            .is_some_and(|text| text.chars().count() > 280)
        {
            return Err(AppError::field(
                "description",
                "must be at most 280 characters",
            ));
        }
        let time_zone = self.time_zone.map(trimmed);
        if time_zone
            .as_ref()
            .and_then(Option::as_deref)
            .is_some_and(|zone| !valid_time_zone(zone))
        {
            return Err(AppError::field("time_zone", "must be an IANA time zone"));
        }
        Ok((description, time_zone))
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct HeartbeatRequest {
    /// The browser's IANA time zone; saved only when the person has none yet.
    pub time_zone: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_needs_an_emoji_or_text() {
        let empty = SetStatusRequest {
            emoji: Some(" ".into()),
            text: None,
            expires_at: None,
        };
        assert!(empty.validate().is_err());
        let ok = SetStatusRequest {
            emoji: Some("🌴".into()),
            text: Some(" Vacation ".into()),
            expires_at: None,
        }
        .validate()
        .unwrap_or_else(|_| panic!("valid status"));
        assert_eq!(ok.text.as_deref(), Some("Vacation"));
    }

    #[test]
    fn time_zones_look_like_iana_names() {
        assert!(valid_time_zone("Europe/Amsterdam"));
        assert!(valid_time_zone("UTC"));
        assert!(valid_time_zone("America/Argentina/Buenos_Aires"));
        assert!(!valid_time_zone("../etc"));
        assert!(!valid_time_zone("Europe Amsterdam"));
    }
}
