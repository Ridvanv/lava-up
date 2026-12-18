use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::model::GitHubRefType;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTaskGitHubLinkRequest {
    pub repo_owner: String,
    pub repo_name: String,
    pub ref_type: GitHubRefType,
    pub ref_name: String,
    pub ref_url: Option<String>,
    pub external_id: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateBranchRequest {
    /// Optional; defaults to configured GITHUB_DEFAULT_OWNER.
    pub repo_owner: Option<String>,
    /// Optional; defaults to configured GITHUB_DEFAULT_REPO.
    pub repo_name: Option<String>,
    /// Base branch/ref to create from; defaults to repository default branch.
    pub base: Option<String>,
    /// Optional branch name suffix; canonical name is generated from task key+title.
    pub name: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TaskGitHubLinkResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub workspace_id: Uuid,
    pub repo_owner: String,
    pub repo_name: String,
    pub ref_type: GitHubRefType,
    pub ref_name: String,
    pub ref_url: Option<String>,
    pub external_id: Option<String>,
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: time::OffsetDateTime,
}

impl From<super::model::TaskGitHubLink> for TaskGitHubLinkResponse {
    fn from(v: super::model::TaskGitHubLink) -> Self {
        Self {
            id: v.id,
            task_id: v.task_id,
            workspace_id: v.workspace_id,
            repo_owner: v.repo_owner,
            repo_name: v.repo_name,
            ref_type: GitHubRefType::parse(&v.ref_type).unwrap_or(GitHubRefType::Branch),
            ref_name: v.ref_name,
            ref_url: v.ref_url,
            external_id: v.external_id,
            created_by: v.created_by,
            created_at: v.created_at,
        }
    }
}
