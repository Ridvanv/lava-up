//! Saved-dashboard response bodies.

use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::dashboards::model::{Dashboard, DashboardVisibility, Widget, WidgetKind, WidgetLayout};

#[derive(Serialize, ToSchema)]
pub struct DashboardResponse {
    pub id: Uuid,
    pub workspace_id: Uuid,
    /// Set only for a group dashboard.
    pub group_id: Option<Uuid>,
    pub owner_id: Uuid,
    pub visibility: DashboardVisibility,
    pub name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

impl From<Dashboard> for DashboardResponse {
    fn from(row: Dashboard) -> Self {
        Self {
            id: row.id,
            workspace_id: row.workspace_id,
            group_id: row.group_id,
            owner_id: row.owner_id,
            visibility: row.visibility,
            name: row.name,
            created_at: row.created_at,
            updated_at: row.updated_at,
            archived_at: row.archived_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct WidgetResponse {
    pub id: Uuid,
    pub dashboard_id: Uuid,
    pub kind: WidgetKind,
    pub title: String,
    pub layout: WidgetLayout,
    /// The typed configuration, including its `kind` tag.
    #[schema(value_type = Object)]
    pub configuration: serde_json::Value,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Widget> for WidgetResponse {
    fn from(row: Widget) -> Self {
        Self {
            id: row.id,
            dashboard_id: row.dashboard_id,
            kind: row.kind,
            title: row.title,
            layout: row.layout.0,
            configuration: serde_json::to_value(&*row.configuration)
                .unwrap_or(serde_json::Value::Null),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct DashboardDetailResponse {
    #[serde(flatten)]
    pub dashboard: DashboardResponse,
    pub widgets: Vec<WidgetResponse>,
}
