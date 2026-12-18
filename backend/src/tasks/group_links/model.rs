use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct TaskGroupLink {
    pub task_id: Uuid,
    pub group_id: Uuid,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
}
