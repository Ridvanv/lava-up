//! Options of dropdown and labels fields (`statuses.manage`).

use uuid::Uuid;

use super::{FieldService, load_field, lock_field, name_conflict};
use crate::{
    error::{AppError, AppResult},
    tasks::fields::{
        model::{Field, MAX_OPTIONS_PER_FIELD},
        repository::options,
        values::{FieldName, NewOption, OptionColor},
    },
    validation::is_complete_order,
    workspaces::model::Viewer,
};

impl FieldService {
    /// Adds an option after the field's last one (at most 100).
    pub async fn add_option(
        &self,
        viewer: Viewer,
        field_id: Uuid,
        option: NewOption,
    ) -> AppResult<Field> {
        let mut transaction = self.db.begin().await?;
        let field = lock_field(&mut transaction, viewer, field_id).await?;
        if !field.kind.has_options() {
            return Err(AppError::conflict(
                "Only dropdown and labels fields have options.",
            ));
        }
        if options::count(&mut *transaction, field_id).await? >= MAX_OPTIONS_PER_FIELD {
            return Err(AppError::conflict("A field can have at most 100 options."));
        }
        options::insert(
            &mut *transaction,
            field_id,
            field.kind,
            option.name.as_str(),
            option.color.as_str(),
        )
        .await
        .map_err(name_conflict)?;
        self.finish(transaction, field_id).await
    }

    /// Renames or recolors an option; tasks that chose it are unaffected.
    pub async fn update_option(
        &self,
        viewer: Viewer,
        id: Uuid,
        name: Option<FieldName>,
        color: Option<OptionColor>,
    ) -> AppResult<Field> {
        let mut transaction = self.db.begin().await?;
        let field_id = option_field(&mut transaction, id).await?;
        lock_field(&mut transaction, viewer, field_id).await?;
        options::update(
            &mut *transaction,
            id,
            name.as_ref().map(FieldName::as_str),
            color.as_ref().map(OptionColor::as_str),
        )
        .await
        .map_err(name_conflict)?;
        self.finish(transaction, field_id).await
    }

    /// Deletes an option; tasks lose the value that chose it.
    pub async fn delete_option(&self, viewer: Viewer, id: Uuid) -> AppResult<Field> {
        let mut transaction = self.db.begin().await?;
        let field_id = option_field(&mut transaction, id).await?;
        lock_field(&mut transaction, viewer, field_id).await?;
        options::delete(&mut *transaction, id).await?;
        self.finish(transaction, field_id).await
    }

    /// Orders the field's options; `ids` must name every option once (`422`).
    /// Dropdown values sort by option position, so their sort keys move too.
    pub async fn reorder_options(
        &self,
        viewer: Viewer,
        field_id: Uuid,
        ids: &[Uuid],
    ) -> AppResult<Field> {
        let mut transaction = self.db.begin().await?;
        let field = lock_field(&mut transaction, viewer, field_id).await?;
        let current: Vec<Uuid> = field.options.iter().map(|option| option.id).collect();
        if !is_complete_order(&current, ids) {
            return Err(AppError::field(
                "option_ids",
                "must list every option of the field exactly once",
            ));
        }
        options::reorder(&mut transaction, field_id, ids).await?;
        self.finish(transaction, field_id).await
    }

    /// Reads the changed field, commits and drops the cached list.
    async fn finish(
        &self,
        mut transaction: sqlx::Transaction<'_, sqlx::Postgres>,
        field_id: Uuid,
    ) -> AppResult<Field> {
        let field = load_field(&mut transaction, field_id).await?;
        transaction.commit().await?;
        self.forget(field.group_id).await;
        Ok(field)
    }
}

/// The field an option belongs to. `404` if the option does not exist.
async fn option_field(connection: &mut sqlx::PgConnection, id: Uuid) -> AppResult<Uuid> {
    Ok(options::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)?
        .field_id)
}
