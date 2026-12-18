//! Task activity (history) entries.

use super::*;

/// What happened to a task. Stored as the `task_activity_kind` Postgres enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "tasks.task_activity_kind", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    Created,
    StatusChanged,
    AssigneeAdded,
    AssigneeRemoved,
    PriorityChanged,
    StartDateChanged,
    DueDateChanged,
    DueDateReached,
    ParentChanged,
    Archived,
    Restored,
    ChecklistItemCompleted,
    ChecklistItemReopened,
    FieldChanged,
    SprintChanged,
    EpicChanged,
    StoryPointsChanged,
    TitleChanged,
    DescriptionChanged,
    TagAdded,
    TagRemoved,
    CommentAdded,
    CommentEdited,
    CommentDeleted,
    LinkAdded,
    LinkRemoved,
    AttachmentAdded,
    AttachmentRemoved,
    BranchLinked,
    BranchUnlinked,
    GitHubCommitLinked,
    GitHubPrLinked,
}

/// One entry for the `task_activity` table.
#[derive(Debug, Clone)]
pub struct NewActivity {
    pub kind: ActivityKind,
    pub details: Value, // kind-specific facts, e.g. {"from": ..., "to": ...}
    pub automation_id: Option<Uuid>, // rule that made the change
    pub chain_depth: i32,
}

impl NewActivity {
    pub fn new(kind: ActivityKind, details: Value) -> Self {
        Self {
            kind,
            details,
            automation_id: None,
            chain_depth: 0,
        }
    }

    /// Stamps the activity with the rule and chain depth of its actor.
    pub fn for_actor(mut self, actor: crate::workspaces::model::Viewer) -> Self {
        self.automation_id = actor.automation_id;
        self.chain_depth = actor.chain_depth;
        self
    }
}
