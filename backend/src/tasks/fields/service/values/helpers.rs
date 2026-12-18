//! Locking, option checks and change recording for field values.

use super::*;

/// Locks the task for an editor and loads the field, which must be an active
/// field of the task's group (`404` / `409`).
pub(super) async fn lock_for_value(
    connection: &mut sqlx::PgConnection,
    editor: TaskEditor,
    task_id: Uuid,
    field_id: Uuid,
) -> AppResult<(Task, Field)> {
    let task = lock_task(connection, editor.viewer, task_id).await?;
    editor.ensure_may_edit(&task)?;
    ensure_active(&task)?;
    let field = load_field(connection, field_id).await?;
    if field.group_id != task.group_id {
        return Err(AppError::NotFound);
    }
    if !access::enforce::can_see_field(
        &mut *connection,
        editor.viewer,
        task.workspace_id,
        field.visibility,
    )
    .await?
    {
        return Err(AppError::NotFound);
    }
    if field.is_archived() {
        return Err(AppError::conflict(
            "Archived fields cannot be set. Restore the field first.",
        ));
    }
    Ok((task, field))
}

/// Dropdown and labels values must name options of the field (`422`).
pub(super) fn ensure_options_exist(field: &Field, value: &FieldValue) -> AppResult<()> {
    let chosen: &[Uuid] = match value {
        FieldValue::Dropdown(option_id) => std::slice::from_ref(option_id),
        FieldValue::Labels(option_ids) => option_ids,
        _ => return Ok(()),
    };
    if chosen
        .iter()
        .all(|option_id| field.option(*option_id).is_some())
    {
        Ok(())
    } else {
        Err(AppError::field("value", "must be options of this field"))
    }
}

pub(super) async fn record_change(
    connection: &mut sqlx::PgConnection,
    editor: TaskEditor,
    task: &Task,
    field_id: Uuid,
    to: Value,
) -> AppResult<()> {
    let from = task
        .fields
        .iter()
        .find(|stored| stored.field_id == field_id)
        .map_or(Value::Null, |stored| json!(stored.value));
    let entry = NewActivity::new(
        ActivityKind::FieldChanged,
        json!({ "field_id": field_id, "from": from, "to": to }),
    )
    .for_actor(editor.viewer);
    activity::record(connection, task.id, editor.viewer.actor_id(), &entry).await?;
    Ok(())
}

pub(super) async fn finish(
    mut transaction: sqlx::Transaction<'_, sqlx::Postgres>,
    task_id: Uuid,
    viewer: crate::workspaces::model::Viewer,
) -> AppResult<Task> {
    let workspace_id = task_rows::find(&mut *transaction, task_id)
        .await?
        .ok_or(AppError::NotFound)?
        .workspace_id;
    let include_manager =
        access::enforce::include_manager_fields(&mut *transaction, viewer, workspace_id).await?;
    let task = task_rows::find_with_visibility(&mut *transaction, task_id, include_manager)
        .await?
        .ok_or(AppError::NotFound)?;
    transaction.commit().await?;
    Ok(task)
}
