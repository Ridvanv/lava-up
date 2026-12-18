//! Actions run in rule order, always through the existing domain services.

mod changes;
mod values;

use anyhow::Context;
use uuid::Uuid;

use crate::{
    automations::{config::Action, model::Automation},
    error::AppResult,
    tasks::{model::Task, service::TaskEditor},
    workspaces::model::Viewer,
};

use super::AutomationService;

impl AutomationService {
    /// Applies every action as the rule's system actor. A failure stops this
    /// attempt; earlier actions keep their own committed transactions.
    pub(super) async fn execute_actions(
        &self,
        rule: &Automation,
        task: &Task,
        actions: &[Action],
        depth: i32,
    ) -> anyhow::Result<()> {
        let viewer = Viewer::automation(rule.id, depth);
        let editor = TaskEditor {
            viewer,
            manages_tasks: true,
        };
        for action in actions {
            match action {
                Action::Notify { users, watchers } => self
                    .notify(rule, task, users, *watchers)
                    .await
                    .with_context(|| format!("action {}", Self::action_name(action)))?,
                _ => self
                    .change(viewer, editor, task, action)
                    .await
                    .with_context(|| format!("action {}", Self::action_name(action)))?,
            }
        }
        Ok(())
    }

    /// A stable label for dry-run output and run errors.
    pub(super) fn action_name(action: &Action) -> &'static str {
        match action {
            Action::SetStatus { .. } => "set_status",
            Action::SetPriority { .. } => "set_priority",
            Action::AddAssignee { .. } => "add_assignee",
            Action::RemoveAssignee { .. } => "remove_assignee",
            Action::AddTag { .. } => "add_tag",
            Action::RemoveTag { .. } => "remove_tag",
            Action::SetField { .. } => "set_field",
            Action::SetRelativeDueDate { .. } => "set_relative_due_date",
            Action::MoveToSprint { .. } => "move_to_sprint",
            Action::MoveToBacklog => "move_to_backlog",
            Action::CreateSubtask { .. } => "create_subtask",
            Action::AddChecklist { .. } => "add_checklist",
            Action::PostComment { .. } => "post_comment",
            Action::Notify { .. } => "notify",
        }
    }

    async fn notify(
        &self,
        rule: &Automation,
        task: &Task,
        users: &[Uuid],
        watchers: bool,
    ) -> AppResult<()> {
        self.deps
            .notifications
            .automation_notified(rule.id, task, users, watchers)
            .await
    }
}
