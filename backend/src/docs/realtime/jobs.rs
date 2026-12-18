//! Background work for co-edited pages: check the merged Markdown, update
//! search and task links, take revisions, and compact the update log.

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    docs::{DocService, realtime},
    infra::BoxFuture,
    jobs::{self, Job},
    workspaces::model::Viewer,
};

/// The only production handler for `doc_page_sync` jobs.
#[derive(Clone)]
pub struct DocSyncJobs {
    db: PgPool,
    docs: DocService,
}

impl DocSyncJobs {
    pub fn new(db: PgPool, docs: DocService) -> Self {
        Self { db, docs }
    }
}

impl jobs::Handler for DocSyncJobs {
    fn handle<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, anyhow::Result<()>> {
        Box::pin(async move {
            let Job::DocPageSync(sync) = job else {
                return Ok(());
            };
            let Some(page) = realtime::repository::page_any(&self.db, sync.page_id).await? else {
                return Ok(());
            };
            // An archived page keeps its update log; there is nothing to index.
            if page.archived {
                return Ok(());
            }
            let state = realtime::repository::state(&self.db, sync.page_id).await?;
            let (_merged, body) =
                realtime::crdt::merged(state.snapshot.as_deref(), &state.updates)?;
            let viewer = self.viewer(sync.page_id).await?;
            self.docs
                .save_coedited_version(viewer, sync.page_id, &body)
                .await?;
            let snapshot_at =
                realtime::repository::snapshot_sequence(&self.db, sync.page_id).await?;
            if state.sequence.saturating_sub(snapshot_at) >= realtime::SNAPSHOT_EVERY {
                let (merged, _) =
                    realtime::crdt::merged(state.snapshot.as_deref(), &state.updates)?;
                realtime::repository::snapshot(
                    &self.db,
                    sync.page_id,
                    page.workspace_id,
                    state.sequence,
                    merged,
                )
                .await?;
            }
            Ok(())
        })
    }
}

impl DocSyncJobs {
    /// Uses the last editor's visibility when checking Markdown links; the
    /// system actor sees all so a seed with no author still validates.
    async fn viewer(&self, page_id: Uuid) -> anyhow::Result<Viewer> {
        let author = realtime::repository::latest_author(&self.db, page_id).await?;
        Ok(match author {
            Some(user_id) => Viewer {
                user_id,
                role: realtime::repository::global_role(&self.db, user_id).await?,
                required: None,
                sees_all: realtime::repository::sees_all(&self.db, user_id).await?,
                automation_id: None,
                chain_depth: 0,
            },
            None => Viewer::automation(Uuid::nil(), 0),
        })
    }
}
