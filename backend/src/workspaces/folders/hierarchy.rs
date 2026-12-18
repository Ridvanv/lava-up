use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::groups::dto::GroupResponse;

#[derive(Serialize, ToSchema)]
pub struct WorkspaceHierarchyResponse {
    pub workspace_id: Uuid,
    /// Whether this is the team space (shown above all spaces; holds the planning).
    pub is_team: bool,
    /// The workspace's planning list (a group kept out of `folders` and `root_groups`), or `null`.
    pub planning_group_id: Option<Uuid>,
    pub folders: Vec<HierarchyFolder>,
    pub root_groups: Vec<HierarchyGroup>,
}

#[derive(Serialize, ToSchema)]
pub struct HierarchyFolder {
    pub id: Uuid,
    pub name: String,
    pub position: i32,
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<time::OffsetDateTime>,
    pub groups: Vec<HierarchyGroup>,
}

#[derive(Serialize, ToSchema)]
pub struct HierarchyGroup {
    #[serde(flatten)]
    pub group: GroupResponse,
    pub linked_task_ids: Vec<Uuid>,
}
