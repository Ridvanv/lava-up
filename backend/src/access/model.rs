use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{auth::Permission, users::model::Role};

/// A membership can only narrow the global role inside one workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "workspaces.workspace_role", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceRole {
    View,
    Edit,
    Manage,
}

impl WorkspaceRole {
    pub fn name(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Edit => "edit",
            Self::Manage => "manage",
        }
    }
}

/// A fixed capability that a workspace may switch off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "workspaces.workspace_feature", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    Docs,
    Dashboards,
    Automations,
    Reporting,
    Sharing,
    Coediting,
}

impl Feature {
    pub const ALL: [Self; 6] = [
        Self::Docs,
        Self::Dashboards,
        Self::Automations,
        Self::Reporting,
        Self::Sharing,
        Self::Coediting,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Docs => "docs",
            Self::Dashboards => "dashboards",
            Self::Automations => "automations",
            Self::Reporting => "reporting",
            Self::Sharing => "sharing",
            Self::Coediting => "coediting",
        }
    }
}

/// Who can see a custom field's definition and values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "tasks.field_visibility", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum FieldVisibility {
    All,
    Manager,
}

impl FieldVisibility {
    pub fn name(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Manager => "manager",
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub struct RoleUpdate {
    pub workspace_role: WorkspaceRole,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub struct FeaturesUpdate {
    /// The complete enabled set; omitted features are disabled, not deleted.
    pub features: Vec<FeatureState>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub struct FeatureState {
    pub feature: Feature,
    pub enabled: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub struct FieldVisibilityUpdate {
    pub field_id: Uuid,
    pub visibility: FieldVisibility,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub struct FieldVisibilityEntry {
    pub field_id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    pub visibility: FieldVisibility,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub struct MemberRoleResponse {
    pub user_id: Uuid,
    pub global_role: Role,
    pub workspace_role: WorkspaceRole,
    pub permissions: Vec<Permission>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub struct WorkspaceAccess {
    pub workspace_id: Uuid,
    pub name: String,
    pub workspace_role: WorkspaceRole,
    /// Global permissions intersected with this workspace's cap.
    pub permissions: Vec<Permission>,
    pub features: Vec<FeatureState>,
    /// Field ids the caller may see in this workspace.
    pub visible_field_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub struct AccessResponse {
    /// The unchanged global permissions from the role matrix.
    pub permissions: Vec<Permission>,
    pub workspaces: Vec<WorkspaceAccess>,
}
