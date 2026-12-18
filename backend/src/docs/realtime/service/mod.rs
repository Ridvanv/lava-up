//! Co-editing application rules: validation, persistence and fan-out.
//!
//! The service is split by operation: `pages` handles subscribe, sync and
//! explicit saves; `edits` handles validated updates, awareness and the fan-out
//! shared by both.

mod edits;
mod pages;

use std::sync::Arc;

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    access::{model::Feature, service::AccessService},
    docs::{DocService, realtime::UpdateLimits},
    error::{AppError, AppResult},
    live::EventHub,
};

/// Ephemeral cursor state sent with one awareness call.
pub struct AwarenessState<'a> {
    pub cursor: &'a [u8],
    pub selection: &'a [u8],
    pub user_name: &'a str,
    pub color: &'a str,
}

/// One service per app instance. The rate-limit windows are local like the hub.
#[derive(Clone)]
pub struct DocRealtimeService {
    pub(super) db: PgPool,
    pub(super) hub: EventHub,
    pub(super) docs: DocService,
    pub(super) access: AccessService,
    pub(super) limits: Arc<UpdateLimits>,
}

impl DocRealtimeService {
    pub fn new(db: PgPool, hub: EventHub, docs: DocService, access: AccessService) -> Self {
        Self {
            db,
            hub,
            docs,
            access,
            limits: Arc::new(UpdateLimits::default()),
        }
    }

    /// A live, unarchived page the caller may see. Archived pages can still be
    /// read through REST, but cannot open an editing connection.
    pub(super) async fn live_page(&self, page_id: Uuid, user_id: Uuid) -> AppResult<PageContext> {
        let context = super::repository::page(&self.db, page_id, user_id)
            .await?
            .ok_or(AppError::NotFound)?;
        self.access
            .require_feature(context.workspace_id, Feature::Docs)
            .await?;
        self.access
            .require_feature(context.workspace_id, Feature::Coediting)
            .await?;
        if context.archived {
            return Err(AppError::conflict("This page is archived and read-only."));
        }
        Ok(context)
    }
}

use super::PageContext;
