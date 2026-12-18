//! The sync job writes the merged Yjs text through the same checked,
//! versioned page-save path as a REST edit. There is no separate co-edited
//! body column: `doc_pages.body`, search text and task links stay in sync.

use uuid::Uuid;

use super::{
    DocService,
    page_state::{lock_live_page, save},
};
use crate::{error::AppResult, workspaces::model::Viewer};

impl DocService {
    /// Saves the merged Markdown of a co-edited page. The body was already
    /// size-checked in the CRDT layer; this applies the reference rules
    /// and bumps the version only when the text actually changed.
    pub async fn save_coedited_version(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        body: &str,
    ) -> AppResult<i32> {
        let mut transaction = self.db.begin().await?;
        let (doc, current) = lock_live_page(self, &mut transaction, viewer, page_id).await?;
        let (saved, newly_mentioned) = save(
            &mut transaction,
            viewer,
            &doc,
            &current,
            &current.title,
            body,
        )
        .await?;
        transaction.commit().await?;
        self.notify_page_mentions(
            doc.workspace_id,
            saved.id,
            &saved.title,
            newly_mentioned,
            viewer.user_id,
        )
        .await?;
        Ok(saved.version)
    }
}
