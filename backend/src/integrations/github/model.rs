use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, sqlx::Type, PartialEq, Eq)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum GitHubRefType {
    Branch,
    PullRequest,
    Commit,
}

impl GitHubRefType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Branch => "branch",
            Self::PullRequest => "pull_request",
            Self::Commit => "commit",
        }
    }
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "branch" => Some(Self::Branch),
            "pull_request" => Some(Self::PullRequest),
            "commit" => Some(Self::Commit),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TaskGitHubLink {
    pub id: Uuid,
    pub task_id: Uuid,
    pub workspace_id: Uuid,
    pub repo_owner: String,
    pub repo_name: String,
    pub ref_type: String,
    pub ref_name: String,
    pub ref_url: Option<String>,
    pub external_id: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
}
