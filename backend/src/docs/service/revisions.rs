//! A page's versions: listing them, reading one, and restoring one. A restore
//! is a save like any other: it bumps the version and keeps a revision.

use uuid::Uuid;

use super::{
    DocService,
    page_state::{lock_live_page, save},
};
use crate::{
    docs::{
        model::{Revision, RevisionRow},
        repository::revisions,
    },
    error::{AppError, AppResult},
    pagination::PageRequest,
    workspaces::model::Viewer,
};

impl DocService {
    /// A page's versions, oldest first, one page after the cursor.
    pub async fn revisions(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        page: PageRequest,
    ) -> AppResult<Vec<RevisionRow>> {
        self.get_page(viewer, page_id).await?;
        revisions::list(&self.db, page_id, page)
            .await
            .map_err(Into::into)
    }

    /// One version of a page, with its body.
    pub async fn revision(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        version: i32,
    ) -> AppResult<Revision> {
        self.get_page(viewer, page_id).await?;
        revisions::find(&self.db, page_id, version)
            .await?
            .ok_or(AppError::NotFound)
    }

    /// Makes an old version the current one (as a new version).
    pub async fn restore_revision(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        version: i32,
    ) -> AppResult<crate::docs::model::Page> {
        let mut transaction = self.db.begin().await?;
        let (doc, current) = lock_live_page(self, &mut transaction, viewer, page_id).await?;
        let old = revisions::find(&mut *transaction, page_id, version)
            .await?
            .ok_or(AppError::NotFound)?;
        let (page, newly_mentioned) = save(
            &mut transaction,
            viewer,
            &doc,
            &current,
            &old.row.title,
            &old.body,
        )
        .await?;
        transaction.commit().await?;
        self.notify_page_mentions(
            doc.workspace_id,
            page.id,
            &page.title,
            newly_mentioned,
            viewer.user_id,
        )
        .await?;
        Ok(page)
    }
}
