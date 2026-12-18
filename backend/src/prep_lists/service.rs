//! Prep list use cases. Prep lists are company-wide, so there is no visibility check beyond the
//! permission the handlers ask for.

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    dto::{PrepListFields, PrepListResponse},
    repository::{self, NAME_UNIQUE_INDEX},
};
use crate::{
    db,
    error::{AppError, AppResult},
};

fn name_conflict(error: sqlx::Error) -> AppError {
    if db::is_unique_violation(&error, NAME_UNIQUE_INDEX) {
        AppError::conflict("A prep list with this name already exists.")
    } else {
        error.into()
    }
}

/// Every prep list (or only `ids`), by name.
pub async fn list(db: &PgPool, ids: Option<&[Uuid]>) -> AppResult<Vec<PrepListResponse>> {
    Ok(repository::list(db, ids)
        .await?
        .into_iter()
        .map(|row| PrepListResponse {
            id: row.id,
            name: row.name,
            steps: row.steps,
            project_ids: row.project_ids,
            updated_at: row.updated_at,
        })
        .collect())
}

async fn get(db: &PgPool, id: Uuid) -> AppResult<PrepListResponse> {
    list(db, Some(&[id])).await?.pop().ok_or(AppError::NotFound)
}

/// Makes the list the default of exactly `project_ids`. `404` if one is not an active project.
async fn set_projects(
    connection: &mut PgConnection,
    id: Uuid,
    project_ids: &[Uuid],
) -> AppResult<()> {
    if repository::missing_projects(&mut *connection, project_ids).await? > 0 {
        return Err(AppError::NotFound);
    }
    repository::unlink_projects(&mut *connection, id, project_ids).await?;
    repository::link_projects(&mut *connection, id, project_ids).await?;
    Ok(())
}

pub async fn create(
    db: &PgPool,
    actor_id: Uuid,
    fields: PrepListFields,
) -> AppResult<PrepListResponse> {
    let name = fields
        .name
        .ok_or_else(|| AppError::field("name", "is required"))?;
    let mut tx = db.begin().await?;
    let id = repository::insert(
        &mut *tx,
        &name,
        fields.steps.as_deref().unwrap_or_default(),
        actor_id,
    )
    .await
    .map_err(name_conflict)?;
    set_projects(
        &mut tx,
        id,
        fields.project_ids.as_deref().unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    get(db, id).await
}

pub async fn update(db: &PgPool, id: Uuid, fields: PrepListFields) -> AppResult<PrepListResponse> {
    let mut tx = db.begin().await?;
    let found = repository::update(
        &mut *tx,
        id,
        fields.name.as_deref(),
        fields.steps.as_deref(),
    )
    .await
    .map_err(name_conflict)?;
    if !found {
        return Err(AppError::NotFound);
    }
    if let Some(project_ids) = fields.project_ids.as_deref() {
        set_projects(&mut tx, id, project_ids).await?;
    }
    tx.commit().await?;
    get(db, id).await
}

pub async fn delete(db: &PgPool, id: Uuid) -> AppResult<()> {
    if repository::delete(db, id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound)
    }
}
