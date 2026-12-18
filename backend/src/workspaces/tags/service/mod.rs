//! Tag use cases: a workspace's tag list, and tags on the workspace itself.
//!
//! Access comes from the workspace: whoever can see it (a member, or an
//! admin) reads its tags and may add new ones; tidying the list and tagging
//! the workspace itself need `workspaces.manage` (checked by the handlers).
//! Every change locks the workspace row, so changes to one workspace's tags
//! run one after another and the limits hold under concurrency.
//!
//! A workspace's tag list is read constantly (every tag picker) and changes
//! rarely, so it is cached in Redis for [`CACHE_TTL`]. Every change deletes
//! the entry after its commit; if that delete fails (Redis down), the TTL
//! bounds how long a stale list can be served. Access is always checked
//! against Postgres first; only the list itself comes from the cache.

mod applied;
mod catalogue;

pub use catalogue::{CreateTag, UpdateTag};

use std::time::Duration;

use sqlx::{PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

use super::{model::Tag, repository, values::matches_search};
use crate::{
    db,
    error::{AppError, AppResult},
    infra::cache::Cache,
    workspaces::{
        self,
        model::{Viewer, Workspace},
    },
};

/// How long a cached tag list may be served without a change.
pub const CACHE_TTL: Duration = Duration::from_secs(300);
const CACHE_MODULE: &str = "tags";

#[derive(Clone)]
pub struct TagService {
    db: PgPool,
    cache: Cache,
}

impl TagService {
    pub fn new(db: PgPool, cache: Cache) -> Self {
        Self { db, cache }
    }

    /// The workspace's tags in alphabetical order, optionally only those
    /// matching a search from `values::parse_search`. `404` if the viewer
    /// cannot see the workspace.
    pub async fn list(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        search: Option<&str>,
    ) -> AppResult<Vec<Tag>> {
        visible_workspace(&self.db, viewer, workspace_id).await?;
        let db = &self.db;
        let tags = self
            .cache
            .get_or_load(&self.cache_key(workspace_id), CACHE_TTL, || async move {
                repository::list(db, workspace_id).await.map(Some)
            })
            .await?
            .unwrap_or_default();
        Ok(match search {
            Some(search) => tags
                .into_iter()
                .filter(|tag| matches_search(&tag.name, search))
                .collect(),
            None => tags,
        })
    }

    /// One tag. `404` if it does not exist or its workspace is not visible.
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Tag> {
        let tag = repository::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        visible_workspace(&self.db, viewer, tag.workspace_id).await?;
        Ok(tag)
    }
}

async fn visible_workspace(
    executor: impl PgExecutor<'_>,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<Workspace> {
    workspaces::repository::find_visible(executor, id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)
}

/// Checks visibility, then locks the workspace row for a change of its tags.
/// Archived workspaces are read-only (`409`).
async fn lock_workspace(connection: &mut PgConnection, viewer: Viewer, id: Uuid) -> AppResult<()> {
    visible_workspace(&mut *connection, viewer, id).await?;
    let workspace = workspaces::repository::find_for_update(connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if workspace.is_archived() {
        return Err(AppError::conflict(
            "Tags of an archived workspace cannot be changed.",
        ));
    }
    Ok(())
}

/// The tag, if it belongs to the given workspace; `404` otherwise, so tags of
/// other workspaces stay invisible.
pub async fn tag_of_workspace(
    connection: &mut PgConnection,
    workspace_id: Uuid,
    tag_id: Uuid,
) -> AppResult<Tag> {
    repository::find(connection, tag_id)
        .await?
        .filter(|tag| tag.workspace_id == workspace_id)
        .ok_or(AppError::NotFound)
}

impl TagService {
    fn cache_key(&self, workspace_id: Uuid) -> String {
        self.cache.key(CACHE_MODULE, &workspace_id.to_string())
    }

    /// Drops the cached list. Call after the change is committed.
    async fn forget(&self, workspace_id: Uuid) {
        self.cache.delete(&[self.cache_key(workspace_id)]).await;
    }
}

/// Turns a duplicate name into `409`; other errors pass through.
fn name_conflict(error: sqlx::Error) -> AppError {
    if db::is_unique_violation(&error, repository::NAME_UNIQUE_INDEX) {
        AppError::conflict("A tag with this name already exists in this workspace.")
    } else {
        error.into()
    }
}
