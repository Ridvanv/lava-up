//! Custom field use cases.
//!
//! Fields belong to a group, so the group decides access, as for statuses:
//! whoever can see the group reads its fields; holders of `statuses.manage`
//! (Admin, Project Manager) define them. Values on tasks follow the task's
//! edit rule (see `tasks::service`). Every change locks the group row first.
//!
//! A group's active fields are read on every task screen and change rarely,
//! so that list is cached in Redis for [`CACHE_TTL`] like the status list
//! is: deleted after every committed change, access always checked in
//! Postgres first, Postgres used when Redis is down.

mod manage;
mod options;
mod space;
mod values;

pub use manage::CreateField;
pub use space::{SpaceField, SpaceFieldOption, SpaceFields};

use std::time::Duration;

use sqlx::{PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

use super::{
    model::{Field, assemble},
    repository::{fields, options as option_rows},
};
use crate::{
    db,
    error::{AppError, AppResult},
    groups,
    infra::cache::Cache,
    live::EventHub,
    workspaces::model::Viewer,
};

/// How long a cached field list may be served without a change.
pub const CACHE_TTL: Duration = Duration::from_secs(300);
const CACHE_MODULE: &str = "fields";

#[derive(Clone)]
pub struct FieldService {
    db: PgPool,
    cache: Cache,
    hub: EventHub,
}

impl FieldService {
    pub fn new(db: PgPool, cache: Cache, hub: EventHub) -> Self {
        Self { db, cache, hub }
    }

    /// A group's fields in order with their options: the active ones (cached)
    /// or the archived ones. Manager-only fields are hidden from callers without
    /// workspace manage capability. `404` if the viewer cannot see the group.
    pub async fn list(
        &self,
        viewer: Viewer,
        group_id: Uuid,
        archived: bool,
    ) -> AppResult<Vec<Field>> {
        let group =
            groups::repository::find_visible(&self.db, group_id, viewer.user_id, viewer.sees_all)
                .await?
                .ok_or(AppError::NotFound)?;
        let include_manager =
            crate::access::enforce::include_manager_fields(&self.db, viewer, group.workspace_id)
                .await?;
        let mut fields = if archived {
            load_group(&self.db, group_id, true).await?
        } else {
            let db = &self.db;
            self.cache
                .get_or_load(&self.cache_key(group_id), CACHE_TTL, || async move {
                    load_group(db, group_id, false).await.map(Some)
                })
                .await?
                .unwrap_or_default()
        };
        if !include_manager {
            fields.retain(|field| field.visibility == crate::access::model::FieldVisibility::All);
        }
        Ok(fields)
    }

    /// One field. `404` if it does not exist, its group is not visible, or
    /// the caller may not see a manager-only field.
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Field> {
        let mut connection = self.db.acquire().await?;
        let field = load_field(&mut connection, id).await?;
        let group = groups::repository::find_visible(
            &mut *connection,
            field.group_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        if !crate::access::enforce::can_see_field(
            &mut *connection,
            viewer,
            group.workspace_id,
            field.visibility,
        )
        .await?
        {
            return Err(AppError::NotFound);
        }
        Ok(field)
    }

    fn cache_key(&self, group_id: Uuid) -> String {
        self.cache.key(CACHE_MODULE, &group_id.to_string())
    }

    /// Drops the cached list. Call after the change is committed.
    async fn forget(&self, group_id: Uuid) {
        self.cache.delete(&[self.cache_key(group_id)]).await;
    }
}

/// The group's fields (active, or archived when `archived`) with options.
async fn load_group(
    executor: impl PgExecutor<'_> + Copy,
    group_id: Uuid,
    archived: bool,
) -> Result<Vec<Field>, sqlx::Error> {
    let rows = fields::list(executor, group_id, archived).await?;
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let options = option_rows::of_fields(executor, &ids).await?;
    Ok(assemble(rows, options))
}

/// One field with its options, whoever asks. `404` if it does not exist.
pub(in crate::tasks) async fn load_field(
    connection: &mut PgConnection,
    id: Uuid,
) -> AppResult<Field> {
    let row = fields::find(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let options = option_rows::of_fields(connection, &[row.id]).await?;
    assemble(vec![row], options)
        .into_iter()
        .next()
        .ok_or(AppError::NotFound)
}

/// Locks a group the viewer can see and checks that it may change.
async fn lock_group(
    connection: &mut PgConnection,
    viewer: Viewer,
    group_id: Uuid,
) -> AppResult<()> {
    let locked = groups::repository::lock_visible(
        &mut *connection,
        group_id,
        viewer.user_id,
        viewer.sees_all,
    )
    .await?
    .ok_or(AppError::NotFound)?;
    locked.ensure_changeable()?;
    crate::access::enforce::require_workspace(&mut *connection, viewer, locked.group.workspace_id)
        .await
}

/// Locks the field's group and returns the field as it is under that lock.
async fn lock_field(connection: &mut PgConnection, viewer: Viewer, id: Uuid) -> AppResult<Field> {
    let group_id = fields::find(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?
        .group_id;
    lock_group(connection, viewer, group_id).await?;
    load_field(connection, id).await
}

/// Turns a duplicate field or option name into `409`; other errors pass through.
fn name_conflict(error: sqlx::Error) -> AppError {
    if db::is_unique_violation(&error, fields::NAME_UNIQUE_INDEX) {
        AppError::conflict("A field with this name already exists in this group.")
    } else if db::is_unique_violation(&error, option_rows::NAME_UNIQUE_INDEX) {
        AppError::conflict("An option with this name already exists in this field.")
    } else {
        error.into()
    }
}
