//! Defining fields (`statuses.manage`): create, rename, archive, restore,
//! delete and reorder.

use uuid::Uuid;

use super::{FieldService, load_field, load_group, lock_field, lock_group, name_conflict};
use crate::{
    error::{AppError, AppResult},
    tasks::fields::{
        model::{Field, FieldKind, MAX_FIELDS_PER_GROUP, MAX_OPTIONS_PER_FIELD},
        repository::{fields, options},
        values::{FieldName, NewOption},
    },
    validation::is_complete_order,
    workspaces::model::Viewer,
};

pub struct CreateField {
    pub name: FieldName,
    pub kind: FieldKind,
    /// Only for dropdown and labels fields.
    pub options: Vec<NewOption>,
}

impl FieldService {
    /// Adds a field after the group's last one, with its first options.
    pub async fn create(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        command: CreateField,
    ) -> AppResult<Field> {
        if !command.options.is_empty() && !command.kind.has_options() {
            return Err(AppError::field(
                "options",
                "only dropdown and labels fields have options",
            ));
        }
        if i64::try_from(command.options.len()).unwrap_or(i64::MAX) > MAX_OPTIONS_PER_FIELD {
            return Err(AppError::field("options", "at most 100 options"));
        }
        let mut transaction = self.db.begin().await?;
        lock_group(&mut transaction, viewer, group_id).await?;
        if fields::count(&mut *transaction, group_id).await? >= MAX_FIELDS_PER_GROUP {
            return Err(AppError::conflict(
                "A group can have at most 50 fields. Delete unused ones first.",
            ));
        }
        let id = fields::insert(
            &mut *transaction,
            group_id,
            command.name.as_str(),
            command.kind,
            viewer.user_id,
        )
        .await
        .map_err(name_conflict)?;
        for option in &command.options {
            options::insert(
                &mut *transaction,
                id,
                command.kind,
                option.name.as_str(),
                option.color.as_str(),
            )
            .await
            .map_err(name_conflict)?;
        }
        let field = load_field(&mut transaction, id).await?;
        transaction.commit().await?;
        self.forget(group_id).await;

        tracing::info!(field_id = %id, %group_id, actor_id = %viewer.user_id, "custom field created");
        Ok(field)
    }

    pub async fn rename(&self, viewer: Viewer, id: Uuid, name: FieldName) -> AppResult<Field> {
        let mut transaction = self.db.begin().await?;
        let current = lock_field(&mut transaction, viewer, id).await?;
        if current.name == name.as_str() {
            return Ok(current);
        }
        fields::rename(&mut *transaction, id, name.as_str())
            .await
            .map_err(name_conflict)?;
        let field = load_field(&mut transaction, id).await?;
        transaction.commit().await?;
        self.forget(field.group_id).await;
        Ok(field)
    }

    /// Hides the field and its values from tasks; values are kept.
    pub async fn archive(&self, viewer: Viewer, id: Uuid) -> AppResult<Field> {
        self.set_archived(viewer, id, true).await
    }

    pub async fn restore(&self, viewer: Viewer, id: Uuid) -> AppResult<Field> {
        self.set_archived(viewer, id, false).await
    }

    async fn set_archived(&self, viewer: Viewer, id: Uuid, archived: bool) -> AppResult<Field> {
        let mut transaction = self.db.begin().await?;
        let current = lock_field(&mut transaction, viewer, id).await?;
        if current.is_archived() == archived {
            return Ok(current);
        }
        fields::set_archived(&mut *transaction, id, archived).await?;
        let field = load_field(&mut transaction, id).await?;
        transaction.commit().await?;
        self.forget(field.group_id).await;
        Ok(field)
    }

    /// Deletes the field with its options and every task's value.
    pub async fn delete(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let current = lock_field(&mut transaction, viewer, id).await?;
        fields::delete(&mut *transaction, id).await?;
        transaction.commit().await?;
        self.forget(current.group_id).await;

        tracing::info!(field_id = %id, actor_id = %viewer.user_id, "custom field deleted");
        Ok(())
    }

    /// Orders the active fields; `ids` must name every active field once
    /// (`422`). Archived fields keep their order behind them.
    pub async fn reorder(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        ids: &[Uuid],
    ) -> AppResult<Vec<Field>> {
        let mut transaction = self.db.begin().await?;
        lock_group(&mut transaction, viewer, group_id).await?;
        let active: Vec<Uuid> = fields::list(&mut *transaction, group_id, false)
            .await?
            .iter()
            .map(|row| row.id)
            .collect();
        if !is_complete_order(&active, ids) {
            return Err(AppError::field(
                "field_ids",
                "must list every active field of the group exactly once",
            ));
        }
        let archived = fields::list(&mut *transaction, group_id, true).await?;
        let mut order = ids.to_vec();
        order.extend(archived.iter().map(|row| row.id));
        fields::reorder(&mut *transaction, group_id, &order).await?;
        transaction.commit().await?;
        self.forget(group_id).await;
        Ok(load_group(&self.db, group_id, false).await?)
    }
}
