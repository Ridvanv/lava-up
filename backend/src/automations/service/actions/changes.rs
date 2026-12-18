//! Task mutations used by automation actions.

use serde_json::Value;
use uuid::Uuid;

use crate::{
    automations::config::Action,
    error::{AppError, AppResult},
    tasks,
    tasks::{
        checklists, comments,
        model::Task,
        service::{CreateTask, TaskEditor},
    },
    workspaces::model::Viewer,
};

use super::super::AutomationService;
use super::values;

impl AutomationService {
    pub(super) async fn change(
        &self,
        viewer: Viewer,
        editor: TaskEditor,
        task: &Task,
        action: &Action,
    ) -> AppResult<()> {
        match action {
            Action::SetStatus { status_id } => {
                self.deps
                    .tasks
                    .update(
                        editor,
                        task.id,
                        values::update(|command| command.status_id = Some(*status_id)),
                    )
                    .await?;
            }
            Action::SetPriority { priority } => {
                self.deps
                    .tasks
                    .update(
                        editor,
                        task.id,
                        values::update(|command| command.priority = Some(Some(*priority))),
                    )
                    .await?;
            }
            Action::SetRelativeDueDate { days, base } => {
                let due = values::relative_due_date(&self.db, task, *days, *base).await?;
                self.deps
                    .tasks
                    .update(
                        editor,
                        task.id,
                        values::update(|command| command.due_date = Some(Some(due))),
                    )
                    .await?;
            }
            Action::AddAssignee { user_id } => {
                self.deps
                    .tasks
                    .add_assignee(viewer, task.id, *user_id)
                    .await?;
            }
            Action::RemoveAssignee { user_id } => {
                self.deps
                    .tasks
                    .remove_assignee(viewer, task.id, *user_id)
                    .await?;
            }
            Action::AddTag { tag_id } => {
                self.deps.tasks.add_tag(editor, task.id, *tag_id).await?;
            }
            Action::RemoveTag { tag_id } => {
                self.deps.tasks.remove_tag(editor, task.id, *tag_id).await?;
            }
            Action::SetField { field_id, value } => {
                let raw: Value = serde_json::to_value(value)
                    .map_err(|error| AppError::Internal(error.into()))?;
                self.deps
                    .fields
                    .set_value(editor, task.id, *field_id, &raw)
                    .await?;
            }
            Action::MoveToSprint { sprint_id } => {
                self.deps
                    .sprints
                    .add_tasks(viewer, *sprint_id, &[task.id])
                    .await?;
            }
            Action::MoveToBacklog => {
                self.deps
                    .sprints
                    .return_to_backlog(viewer, task.group_id, &[task.id])
                    .await?;
            }
            Action::CreateSubtask { title } => {
                let title = tasks::values::TaskTitle::parse(title)
                    .map_err(|message| AppError::field("actions", message))?;
                self.deps
                    .tasks
                    .create(
                        viewer,
                        task.group_id,
                        CreateTask {
                            title,
                            description: None,
                            kind: tasks::model::TaskKind::Task,
                            parent_task_id: Some(task.id),
                            status_id: None,
                            priority: None,
                            story_points: None,
                            start_date: None,
                            due_date: None,
                        },
                    )
                    .await?;
            }
            Action::AddChecklist { name } => {
                let name = checklists::values::ChecklistName::parse(name)
                    .map_err(|message| AppError::field("actions", message))?;
                self.deps.checklists.create(editor, task.id, name).await?;
            }
            Action::PostComment { body } => {
                let body = comments::values::CommentBody::parse(body)
                    .map_err(|message| AppError::field("actions", message))?;
                let comment = self.deps.comments.create(viewer, task.id, &body).await?;
                // The service keeps only people who can see the task.
                let mentioned: Vec<Uuid> =
                    comment.mentions.iter().map(|label| label.user_id).collect();
                self.deps
                    .notifications
                    .automation_commented(task, &mentioned)
                    .await?;
            }
            Action::Notify { .. } => {}
        }
        Ok(())
    }
}
