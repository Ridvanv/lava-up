use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct WorkspaceFolder {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    pub position: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub archived_at: Option<OffsetDateTime>,
}

impl WorkspaceFolder {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }
}
