//! Audit log: an append-only record of security-relevant events.
//!
//! Other modules record events with [`repository::record`] inside the same
//! transaction as the change. Admins read the log through `GET /api/v1/audit-events`.

mod action;
pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;

use axum::{Router, routing::get};
use sqlx::PgPool;

pub use model::{AuditAction, AuditContext, NewAuditEvent};

use crate::{error::AppResult, http::paths, pagination::PageRequest, state::AppState};
use model::AuditEvent;
use repository::AuditFilter;

pub fn routes() -> Router<AppState> {
    Router::new().route(paths::audit::COLLECTION, get(handlers::list))
}

#[derive(Clone)]
pub struct AuditService {
    db: PgPool,
}

impl AuditService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Up to `page.fetch_limit()` events; see [`crate::pagination::Paginated::from_rows`].
    pub async fn list(
        &self,
        filter: &AuditFilter,
        page: PageRequest,
    ) -> AppResult<Vec<AuditEvent>> {
        Ok(repository::list(&self.db, filter, page).await?)
    }
}
