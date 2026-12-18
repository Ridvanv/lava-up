//! Pages: the tree (children, creating, moving), content (edits, archiving)
//! and the rules that keep them consistent.

use uuid::Uuid;

use super::{
    DocService, content, lock_writable_doc,
    page_state::{check_parent, lock_live_page, reload, save},
};
use crate::{
    docs::{
        model::{Page, PageRow},
        repository::{self, links, pages::NewPage, revisions},
        values::{PageBody, PageTitle},
    },
    error::{AppError, AppResult},
    pagination::sorted::SortedPageRequest,
    workspaces::model::Viewer,
};

/// A requested content change: the version the edit started from, and the
/// fields it changes (`None` leaves a field as it is).
pub struct PageEdit {
    pub version: i32,
    pub title: Option<PageTitle>,
    pub body: Option<PageBody>,
}

/// A requested move: the new parent (`None` for the top level), and the
/// sibling to place the page after (`None` to make it the first).
pub struct PageMove {
    pub parent_page_id: Option<Uuid>,
    pub after_page_id: Option<Uuid>,
}

/// The sort of a children list: by position.
pub const POSITION_SORT: u8 = 1;

impl DocService {
    /// The top-level pages of a doc, or the children of `parent`, live or
    /// archived, by position. `404` if the doc or the parent is not visible.
    pub async fn children(
        &self,
        viewer: Viewer,
        doc_id: Uuid,
        parent: Option<Uuid>,
        archived: bool,
        page: SortedPageRequest,
    ) -> AppResult<Vec<PageRow>> {
        self.visible_doc(viewer, doc_id).await?;
        if let Some(parent_id) = parent {
            let parent_page = self.get_page(viewer, parent_id).await?;
            if parent_page.doc_id != doc_id {
                return Err(AppError::NotFound);
            }
        }
        repository::pages::children(&self.db, doc_id, parent, archived, page)
            .await
            .map_err(Into::into)
    }

    /// A page the viewer may see, archived pages included.
    pub async fn get_page(&self, viewer: Viewer, id: Uuid) -> AppResult<Page> {
        let page = repository::pages::find(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        self.visible_doc(viewer, page.doc_id).await?;
        Ok(page)
    }

    /// Adds a page to a doc, under `parent` when given, at the end of its
    /// siblings. The page starts at version 1, with a first revision.
    pub async fn create_page(
        &self,
        viewer: Viewer,
        doc_id: Uuid,
        title: &PageTitle,
        body: &PageBody,
        parent: Option<Uuid>,
    ) -> AppResult<Page> {
        let mut transaction = self.db.begin().await?;
        let doc = lock_writable_doc(self, &mut transaction, viewer, doc_id).await?;
        let depth = match parent {
            None => 0,
            Some(parent_id) => {
                let parent_page = check_parent(&mut transaction, &doc, parent_id).await?;
                parent_page.depth + 1
            }
        };
        let id = Uuid::now_v7();
        let checked = content::check_body(
            &mut transaction,
            viewer,
            doc.workspace_id,
            id,
            body.as_str(),
        )
        .await?;
        let position = repository::pages::next_position(&mut *transaction, doc.id, parent).await?;
        repository::pages::insert(
            &mut *transaction,
            &NewPage {
                id,
                doc_id: doc.id,
                workspace_id: doc.workspace_id,
                parent_page_id: parent,
                depth,
                position,
                title: title.as_str(),
                body: body.as_str(),
                plain_text: &checked.plain_text,
                author: viewer.user_id,
            },
        )
        .await?;
        revisions::insert(
            &mut transaction,
            id,
            1,
            title.as_str(),
            body.as_str(),
            viewer.user_id,
        )
        .await?;
        links::replace(&mut transaction, id, doc.workspace_id, &checked.task_ids).await?;
        repository::user_links::replace(&mut transaction, id, doc.workspace_id, &checked.user_ids)
            .await?;
        repository::page_links::replace(&mut transaction, id, doc.workspace_id, &checked.page_ids)
            .await?;
        let page = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        self.notify_page_mentions(
            doc.workspace_id,
            page.id,
            &page.title,
            checked.user_ids,
            viewer.user_id,
        )
        .await?;
        Ok(page)
    }

    /// Changes a live page's title or body. `409` with the current version
    /// when `edit.version` is not the page's version.
    pub async fn edit_page(&self, viewer: Viewer, id: Uuid, edit: PageEdit) -> AppResult<Page> {
        let mut transaction = self.db.begin().await?;
        let (doc, current) = lock_live_page(self, &mut transaction, viewer, id).await?;
        if edit.version != current.version {
            return Err(AppError::StaleVersion {
                current: current.version,
            });
        }
        let title = edit
            .title
            .map_or_else(|| current.title.clone(), |title| title.as_str().to_owned());
        let body = edit
            .body
            .map_or_else(|| current.body.clone(), |body| body.as_str().to_owned());
        let (page, newly_mentioned) =
            save(&mut transaction, viewer, &doc, &current, &title, &body).await?;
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

    /// Archives or restores a page. Archived pages are read-only, except for
    /// this call.
    pub async fn set_page_archived(
        &self,
        viewer: Viewer,
        id: Uuid,
        archived: bool,
    ) -> AppResult<Page> {
        let mut transaction = self.db.begin().await?;
        let page = repository::pages::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        lock_writable_doc(self, &mut transaction, viewer, page.doc_id).await?;
        let page = repository::pages::lock(&mut transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if page.is_archived() == archived {
            return Ok(page);
        }
        repository::pages::set_archived(&mut *transaction, id, archived).await?;
        let page = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(page)
    }
}
