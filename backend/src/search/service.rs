//! Search use cases.

use sqlx::PgPool;
use uuid::Uuid;

use super::repository::{self, HitRow, KeyQuery};
use crate::{
    error::{AppError, AppResult},
    pagination::sorted::SortedPageRequest,
    tasks::values::parse_task_key,
    workspaces::{self, model::Viewer},
};

#[derive(Clone)]
pub struct SearchService {
    db: PgPool,
}

impl SearchService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// The matches in the workspace, best first. `404` if the workspace is not visible.
    pub async fn search(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        text: &str,
        page: SortedPageRequest,
    ) -> AppResult<Vec<HitRow>> {
        workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        // A query shaped like a task key (`WEB-142`) also finds that task by its key.
        let key = parse_task_key(text).map(|(group_key, number)| KeyQuery {
            group_key: group_key.as_str().to_owned(),
            number,
        });
        repository::search(
            &self.db,
            workspace_id,
            text,
            key,
            viewer.user_id,
            viewer.sees_all,
            page,
        )
        .await
        .map_err(Into::into)
    }
}
