//! Parses raw JSON into typed rules and checks every referenced object.

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Action, AutomationConfig, Condition, StatusSelector, Trigger, refs};
use crate::{
    error::{AppError, AppResult},
    sprints, tasks,
    workspaces::tags,
};

/// Each part is parsed separately so an error names the field the client sent.
pub fn parse_config(
    trigger: &Value,
    conditions: &Value,
    actions: &Value,
) -> AppResult<AutomationConfig> {
    let trigger = serde_json::from_value(trigger.clone())
        .map_err(|error| AppError::field("trigger", error.to_string()))?;
    let conditions = serde_json::from_value(conditions.clone())
        .map_err(|error| AppError::field("conditions", error.to_string()))?;
    let actions = serde_json::from_value(actions.clone())
        .map_err(|error| AppError::field("actions", error.to_string()))?;
    let config = AutomationConfig {
        trigger,
        conditions,
        actions,
    };
    config.validate()?;
    Ok(config)
}

/// Checks that every id names an object of the rule's group (or workspace),
/// that write targets are active, and that field values fit their field kind.
pub async fn validate_references(
    connection: &mut PgConnection,
    group_id: Uuid,
    workspace_id: Uuid,
    config: &AutomationConfig,
) -> AppResult<()> {
    validate_trigger(connection, group_id, &config.trigger).await?;
    for condition in &config.conditions {
        validate_condition(connection, group_id, workspace_id, condition).await?;
    }
    for action in &config.actions {
        validate_action(connection, group_id, workspace_id, action).await?;
    }
    Ok(())
}

async fn validate_trigger(
    connection: &mut PgConnection,
    group_id: Uuid,
    trigger: &Trigger,
) -> AppResult<()> {
    match trigger {
        Trigger::StatusChanged { from, to } => {
            for selector in [from, to].into_iter().flatten() {
                if let StatusSelector::Status { status_id } = selector {
                    refs::ensure_status(connection, group_id, *status_id, false).await?;
                }
            }
            Ok(())
        }
        Trigger::CustomFieldChanged { field_id: Some(id) } => {
            refs::ensure_field(connection, group_id, *id, None, None)
                .await
                .map(|_| ())
        }
        _ => Ok(()),
    }
}

async fn validate_condition(
    connection: &mut PgConnection,
    group_id: Uuid,
    workspace_id: Uuid,
    condition: &Condition,
) -> AppResult<()> {
    match condition {
        Condition::StatusIn { statuses, .. } => {
            for id in statuses {
                refs::ensure_status(connection, group_id, *id, false).await?;
            }
            Ok(())
        }
        Condition::HasTag { tag_id } => {
            tags::service::tag_of_workspace(connection, workspace_id, *tag_id)
                .await
                .map(|_| ())
        }
        Condition::AssigneeIncludes { user_id } => refs::ensure_user(connection, *user_id).await,
        Condition::TaskIn { task_ids } => {
            let found = tasks::repository::find_many(&mut *connection, task_ids).await?;
            let all_here = task_ids.iter().all(|id| {
                found
                    .iter()
                    .any(|task| task.id == *id && task.group_id == group_id)
            });
            if !all_here {
                return Err(AppError::field(
                    "conditions",
                    "tasks must belong to the group",
                ));
            }
            Ok(())
        }
        Condition::Sprint {
            sprint_id: Some(sprint_id),
            ..
        } => {
            let sprint = sprints::repository::find(&mut *connection, *sprint_id)
                .await?
                .ok_or_else(|| AppError::field("conditions", "unknown sprint"))?;
            if sprint.group_id != group_id {
                return Err(AppError::field(
                    "conditions",
                    "sprint must belong to the group",
                ));
            }
            Ok(())
        }
        Condition::Field {
            field_id,
            comparison,
            value,
        } => refs::ensure_field(
            connection,
            group_id,
            *field_id,
            Some(*comparison),
            Some(value),
        )
        .await
        .map(|_| ()),
        _ => Ok(()),
    }
}

async fn validate_action(
    connection: &mut PgConnection,
    group_id: Uuid,
    workspace_id: Uuid,
    action: &Action,
) -> AppResult<()> {
    match action {
        Action::SetStatus { status_id } => {
            refs::ensure_status(connection, group_id, *status_id, true).await
        }
        Action::AddAssignee { user_id } | Action::RemoveAssignee { user_id } => {
            refs::ensure_user(connection, *user_id).await
        }
        Action::AddTag { tag_id } | Action::RemoveTag { tag_id } => {
            tags::service::tag_of_workspace(connection, workspace_id, *tag_id)
                .await
                .map(|_| ())
        }
        Action::SetField { field_id, value } => {
            let kind = refs::ensure_field(connection, group_id, *field_id, None, None).await?;
            refs::parse_value(kind, value)?;
            Ok(())
        }
        Action::MoveToSprint { sprint_id } => {
            let sprint = sprints::repository::find(&mut *connection, *sprint_id)
                .await?
                .ok_or_else(|| AppError::field("actions", "unknown sprint"))?;
            if sprint.group_id != group_id {
                return Err(AppError::field(
                    "actions",
                    "sprint must belong to the group",
                ));
            }
            if !sprint.status.is_open() {
                return Err(AppError::field("actions", "sprint is completed"));
            }
            Ok(())
        }
        Action::Notify { users, .. } => {
            for id in users {
                refs::ensure_user(connection, *id).await?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
