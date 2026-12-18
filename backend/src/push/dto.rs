use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::PushPlatform;

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterDeviceRequest {
    pub platform: PushPlatform,
    /// Provider device token. Never returned in responses.
    #[schema(example = "fcm-token")]
    pub token: String,
    #[serde(default)]
    pub app_id: Option<String>,
    #[serde(default)]
    pub device_name: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PushDeviceResponse {
    pub id: Uuid,
    pub platform: PushPlatform,
    pub app_id: Option<String>,
    pub device_name: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub last_seen_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub invalidated_at: Option<OffsetDateTime>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PushPreferenceResponse {
    pub push_enabled: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdatePushPreferenceRequest {
    pub push_enabled: bool,
}
