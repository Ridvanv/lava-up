//! The pages that link to a task.

use uuid::Uuid;

use super::DocService;
use crate::{
    docs::{model::Backlink, repository::links},
    error::AppResult,
    pagination::PageRequest,
    workspaces::model::Viewer,
};

impl DocService {
    /// The live pages that link to the task and that the viewer may see. `404`
    /// if the task is not visible.
    pub async fn backlinks(
        &self,
        viewer: Viewer,
        task_id: Uuid,
        page: PageRequest,
    ) -> AppResult<Vec<Backlink>> {
        self.tasks.get(viewer, task_id).await?;
        links::backlinks_of_task(&self.db, task_id, viewer.user_id, viewer.sees_all, page)
            .await
            .map_err(Into::into)
    }
}
