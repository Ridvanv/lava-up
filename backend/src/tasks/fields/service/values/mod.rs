//! Field values on tasks (whoever may edit the task).

use serde_json::{Value, json};
use uuid::Uuid;

use super::{FieldService, load_field};
use crate::{
    access, db,
    error::{AppError, AppResult},
    tasks::{
        fields::{
            model::Field,
            repository::values::{self, StoredValue, USER_GROUP_MEMBER_FOREIGN_KEY},
            value::FieldValue,
        },
        model::{ActivityKind, NewActivity, Task},
        repository::{self as task_rows, activity},
        service::{TaskEditor, ensure_active, lock_task},
    },
};

mod helpers;
use helpers::*;

impl FieldService {
    /// Sets the task's value of a field of its group, parsed by the field's
    /// kind (`422` if invalid). Archived fields cannot be set (`409`).
    pub async fn set_value(
        &self,
        editor: TaskEditor,
        task_id: Uuid,
        field_id: Uuid,
        raw: &Value,
    ) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let (task, field) = lock_for_value(&mut transaction, editor, task_id, field_id).await?;
        let value = FieldValue::parse(field.kind, raw)
            .map_err(|message| AppError::field("value", message))?;
        ensure_options_exist(&field, &value)?;

        if let FieldValue::Labels(option_ids) = &value {
            values::set_labels(
                &mut transaction,
                task.id,
                task.group_id,
                field.id,
                option_ids,
            )
            .await?;
        } else {
            let match_key = value.match_key().unwrap_or_default();
            let option_position = match &value {
                FieldValue::Dropdown(option_id) => {
                    field.option(*option_id).map(|option| option.position)
                }
                _ => None,
            };
            let mut stored = StoredValue {
                task_id: task.id,
                group_id: task.group_id,
                field_id: field.id,
                kind: field.kind,
                text_value: None,
                number_value: None,
                date_value: None,
                bool_value: None,
                option_id: None,
                user_id: None,
                sort_key: value.sort_key(option_position),
                match_key: &match_key,
                updated_by: editor.viewer.actor_id(),
            };
            match &value {
                FieldValue::Text(text) | FieldValue::Url(text) | FieldValue::Email(text) => {
                    stored.text_value = Some(text)
                }
                FieldValue::Number(number) => stored.number_value = Some(*number),
                FieldValue::Date(date) => stored.date_value = Some(*date),
                FieldValue::Checkbox(checked) => stored.bool_value = Some(*checked),
                FieldValue::Dropdown(option_id) => stored.option_id = Some(*option_id),
                FieldValue::User(user_id) => stored.user_id = Some(*user_id),
                FieldValue::Labels(_) => {}
            }
            values::upsert(&mut *transaction, &stored)
                .await
                .map_err(|error| {
                    if db::is_foreign_key_violation(&error, USER_GROUP_MEMBER_FOREIGN_KEY) {
                        AppError::conflict("Only members of the task's group can be chosen.")
                    } else {
                        error.into()
                    }
                })?;
        }
        let to_json = value.to_json();
        record_change(&mut transaction, editor, &task, field.id, to_json.clone()).await?;
        let task = finish(transaction, task.id, editor.viewer).await?;
        self.publish_field_changed(
            &task,
            field.id,
            editor.viewer.actor_id(),
            Some(to_json),
            false,
        )
        .await;
        Ok(task)
    }

    /// Removes the task's value of the field. `404` if it had none.
    pub async fn clear_value(
        &self,
        editor: TaskEditor,
        task_id: Uuid,
        field_id: Uuid,
    ) -> AppResult<Task> {
        let mut transaction = self.db.begin().await?;
        let (task, field) = lock_for_value(&mut transaction, editor, task_id, field_id).await?;
        if !values::clear(&mut transaction, task.id, field.id).await? {
            return Err(AppError::NotFound);
        }
        record_change(&mut transaction, editor, &task, field.id, Value::Null).await?;
        let task = finish(transaction, task.id, editor.viewer).await?;
        self.publish_field_changed(&task, field.id, editor.viewer.actor_id(), None, true)
            .await;
        Ok(task)
    }

    async fn publish_field_changed(
        &self,
        task: &Task,
        field_id: Uuid,
        actor_id: Option<Uuid>,
        value: Option<Value>,
        cleared: bool,
    ) {
        let recipients = match crate::live::repository::task_recipients(&self.db, task.id).await {
            Ok(r) => r,
            Err(_) => return,
        };
        let updated_at = values::updated_at(&self.db, task.id, field_id)
            .await
            .ok()
            .flatten()
            .unwrap_or_else(time::OffsetDateTime::now_utc);
        let value_json = value
            .map(|v| serde_json::to_vec(&v).unwrap_or_default())
            .unwrap_or_default();
        self.hub
            .publish(crate::live::model::LiveEvent {
                id: Uuid::now_v7(),
                occurred_at: time::OffsetDateTime::now_utc(),
                recipients,
                cursor: None,
                payload: crate::lavaup::live::v1::__buffa::oneof::event_envelope::Payload::TaskFieldValueChanged(
                    Box::new(crate::lavaup::live::v1::TaskFieldValueChangedEvent {
                        task_id: task.id.to_string(),
                        field_id: field_id.to_string(),
                        workspace_id: task.workspace_id.to_string(),
                        group_id: task.group_id.to_string(),
                        actor_id: actor_id.map(|id| id.to_string()),
                        value_json,
                        updated_at: updated_at
                            .format(&time::format_description::well_known::Rfc3339)
                            .unwrap_or_default(),
                        cleared,
                        ..Default::default()
                    }),
                ),
            })
            .await;
    }
}
