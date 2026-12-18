//! Doc use cases.
//!
//! Who may see a doc is `doc_is_visible` in the database: a group doc is seen
//! by the group's members, a workspace doc by the workspace's members, and
//! admins see every doc. Anything else is `404`. Writes lock the doc's scope
//! (its group, or its workspace) first, then the doc, then the page, so writes
//! to one group run one after another and never race with archiving. An
//! archived doc or page is read-only until it is restored.

mod backlinks;
mod coedit;
mod content;
mod docs;
mod files;
mod page_state;
mod pages;
mod revisions;
mod tree;

pub use pages::{POSITION_SORT, PageEdit, PageMove};

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{Doc, Page},
    repository,
};
use crate::{
    access::{model::Feature, service::AccessService},
    auth::{AuthSession, Permission},
    error::{AppError, AppResult},
    groups,
    live::NotificationService,
    tasks::{TaskService, attachments::AttachmentService},
    workspaces::{self, model::Viewer},
};

mod locks;
use locks::*;

#[derive(Clone)]
pub struct DocService {
    db: PgPool,
    access: AccessService,
    /// Checks the tasks a page links to.
    tasks: TaskService,
    /// Stores and records the files of pages.
    attachments: AttachmentService,
    notifications: NotificationService,
}

impl DocService {
    pub fn new(
        db: PgPool,
        access: AccessService,
        tasks: TaskService,
        attachments: AttachmentService,
        notifications: NotificationService,
    ) -> Self {
        Self {
            db,
            access,
            tasks,
            attachments,
            notifications,
        }
    }

    pub async fn page_blocks(
        &self,
        viewer: Viewer,
        page_id: Uuid,
    ) -> AppResult<Vec<crate::docs::blocks::Block>> {
        let page = self.get_page(viewer, page_id).await?;
        let mut conn = self.db.acquire().await?;
        crate::docs::blocks::load_or_build(&mut conn, page.id, page.version, &page.body).await
    }

    pub async fn replace_page_blocks(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        version: i32,
        blocks: &[crate::docs::blocks::Block],
    ) -> AppResult<Page> {
        let body = crate::docs::blocks::validate_and_render(blocks)?;
        let body = crate::docs::values::PageBody::parse(&body)
            .map_err(|msg| AppError::field("blocks", msg))?;
        let mut tx = self.db.begin().await?;
        let (doc, current) = page_state::lock_live_page(self, &mut tx, viewer, page_id).await?;
        if version != current.version {
            return Err(AppError::StaleVersion {
                current: current.version,
            });
        }
        let (page, newly_mentioned) = page_state::save(
            &mut tx,
            viewer,
            &doc,
            &current,
            &current.title,
            body.as_str(),
        )
        .await?;
        crate::docs::blocks::store(&mut tx, page.id, page.version, blocks).await?;
        tx.commit().await?;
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

/// Who acts on a doc: the viewer, and whether they manage groups (who may
/// archive any doc, not only their own).
#[derive(Debug, Clone, Copy)]
pub struct DocEditor {
    pub viewer: Viewer,
    pub manages_groups: bool,
}

impl DocEditor {
    pub fn of(session: &AuthSession) -> Self {
        Self {
            viewer: Viewer::of(session),
            manages_groups: session.has_permission(Permission::GroupsManage),
        }
    }
}

impl DocService {
    async fn notify_page_mentions(
        &self,
        workspace_id: Uuid,
        page_id: Uuid,
        page_title: &str,
        mentioned: Vec<Uuid>,
        actor_id: Uuid,
    ) -> AppResult<()> {
        if mentioned.is_empty() {
            return Ok(());
        }
        self.notifications
            .page_mention_created(workspace_id, page_id, mentioned, actor_id, page_title)
            .await
    }

    async fn visible_doc(&self, viewer: Viewer, id: Uuid) -> AppResult<Doc> {
        let doc = repository::docs::find_visible(&self.db, id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
        self.access
            .require_feature(doc.workspace_id, Feature::Docs)
            .await?;
        Ok(doc)
    }
}
