//! Workspace use cases.
//!
//! Reads take a [`Viewer`], so visibility is decided in one place: admins see
//! every workspace, everyone else only the non-archived workspaces they belong
//! to. An invisible workspace is reported as `NotFound`, never `Forbidden`, so
//! its existence is not revealed.

mod members;
mod point_scale;
mod time_zone;
mod workspaces;

pub use workspaces::{CreateWorkspace, UpdateWorkspace};

use sqlx::PgPool;
use uuid::Uuid;

use super::{
    model::{Viewer, Workspace},
    repository,
};
use crate::{
    db,
    error::{AppError, AppResult},
    pagination::PageRequest,
};

#[derive(Clone)]
pub struct WorkspaceService {
    db: PgPool,
}

impl WorkspaceService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Up to `page.fetch_limit()` workspaces; see [`crate::pagination::Paginated::from_rows`].
    /// `archived` only has an effect for viewers who see all workspaces.
    pub async fn list(
        &self,
        viewer: Viewer,
        archived: bool,
        page: PageRequest,
    ) -> AppResult<Vec<Workspace>> {
        Ok(
            repository::list_visible(&self.db, viewer.user_id, viewer.sees_all, archived, page)
                .await?,
        )
    }

    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Workspace> {
        repository::find_visible(&self.db, id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)
    }
}

/// Turns a duplicate active name into `409`; other errors pass through.
fn name_conflict(error: sqlx::Error) -> AppError {
    if db::is_unique_violation(&error, repository::NAME_UNIQUE_INDEX) {
        AppError::conflict("A workspace with this name already exists.")
    } else {
        error.into()
    }
}
