use std::fmt;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "notifications.push_platform", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum PushPlatform {
    Android,
    Ios,
}

/// `Debug` is written by hand so the provider token never reaches a log line.
#[derive(Clone)]
pub struct PushDevice {
    pub id: Uuid,
    pub user_id: Uuid,
    pub platform: PushPlatform,
    pub token: String,
    pub app_id: Option<String>,
    pub device_name: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub last_seen_at: OffsetDateTime,
    pub invalidated_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone, Copy)]
pub struct PushPreference {
    pub user_id: Uuid,
    pub push_enabled: bool,
    pub updated_at: OffsetDateTime,
}

impl fmt::Debug for PushDevice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PushDevice")
            .field("id", &self.id)
            .field("user_id", &self.user_id)
            .field("platform", &self.platform)
            .field("token", &"<redacted>")
            .field("app_id", &self.app_id)
            .field("device_name", &self.device_name)
            .field("invalidated_at", &self.invalidated_at)
            .finish_non_exhaustive()
    }
}
