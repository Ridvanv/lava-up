//! Validated updates, ephemeral awareness and the typed page fan-out.

use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    docs::realtime::{crdt, repository, subscriptions},
    error::{AppError, AppResult},
    lavaup::live::v1::{
        __buffa::oneof::event_envelope::Payload, AwarenessEvent, DocChangedEvent,
        DocSubscriptionEndedEvent,
    },
    live::LiveEvent,
    workspaces::model::Viewer,
};

use super::{AwarenessState, DocRealtimeService};

/// Cursor and selection are tiny Yjs awareness structs; anything larger is
/// not a cursor and must not be fanned out.
const MAX_AWARENESS_BYTES: usize = 8 * 1024;

impl DocRealtimeService {
    /// Validates, appends and fans out one CRDT update. Visibility is checked
    /// again here, not only at subscribe, so a revoked editor is refused.
    pub async fn update(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        connection_id: Uuid,
        bytes: &[u8],
    ) -> AppResult<i64> {
        let context = self.live_page(page_id, viewer.user_id).await?;
        subscriptions::open(
            &self.db,
            page_id,
            context.workspace_id,
            viewer.user_id,
            connection_id,
        )
        .await?;
        if !self.limits.allow(connection_id) {
            return Err(AppError::BadRequest("too many page updates".into()));
        }
        let state = repository::state(&self.db, page_id).await?;
        crdt::apply(state.snapshot.as_deref(), &state.updates, bytes)?;
        let sequence = repository::append(
            &self.db,
            page_id,
            context.workspace_id,
            viewer.actor_id(),
            connection_id,
            bytes.to_vec(),
        )
        .await?;
        let event = LiveEvent {
            id: Uuid::now_v7(),
            occurred_at: OffsetDateTime::now_utc(),
            recipients: Vec::new(),
            cursor: None,
            payload: Payload::DocChanged(Box::new(DocChangedEvent {
                page_id: page_id.to_string(),
                workspace_id: context.workspace_id.to_string(),
                update: bytes.to_vec(),
                sequence: sequence as u64,
                connection_id: Some(connection_id.to_string()),
                ..Default::default()
            })),
        };
        self.publish(page_id, event).await?;
        Ok(sequence)
    }

    /// Fans out ephemeral cursor state; nothing is written to Postgres.
    pub async fn awareness(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        connection_id: Uuid,
        state: AwarenessState<'_>,
    ) -> AppResult<()> {
        let context = self.live_page(page_id, viewer.user_id).await?;
        subscriptions::open(
            &self.db,
            page_id,
            context.workspace_id,
            viewer.user_id,
            connection_id,
        )
        .await?;
        if state.cursor.len() > MAX_AWARENESS_BYTES || state.selection.len() > MAX_AWARENESS_BYTES {
            return Err(AppError::field("cursor", "awareness state is too large"));
        }
        if state.user_name.len() > 200 || state.color.len() > 32 {
            return Err(AppError::field(
                "user_name",
                "awareness identity is too long",
            ));
        }
        let event = LiveEvent {
            id: Uuid::now_v7(),
            occurred_at: OffsetDateTime::now_utc(),
            recipients: Vec::new(),
            cursor: None,
            payload: Payload::Awareness(Box::new(AwarenessEvent {
                page_id: page_id.to_string(),
                user_id: viewer.user_id.to_string(),
                user_name: state.user_name.to_owned(),
                color: state.color.to_owned(),
                cursor: state.cursor.to_vec(),
                selection: state.selection.to_vec(),
                connection_id: connection_id.to_string(),
                ..Default::default()
            })),
        };
        self.publish(page_id, event).await
    }

    /// Ends subscriptions of one archived page. Called by the REST
    /// archive handler, so an open editor learns about it without waiting for
    /// another update on the page.
    pub async fn end_page(&self, page_id: Uuid) -> AppResult<()> {
        self.end(page_id).await
    }

    /// Ends subscriptions of every page of an archived doc.
    pub async fn end_doc(&self, doc_id: Uuid) -> AppResult<()> {
        for page_id in repository::doc_pages(&self.db, doc_id).await? {
            self.end(page_id).await?;
        }
        Ok(())
    }

    /// Ends subscriptions whose access changed, then fans out to the rest.
    async fn publish(&self, page_id: Uuid, mut event: LiveEvent) -> AppResult<()> {
        self.end(page_id).await?;
        event.recipients = subscriptions::recipients(&self.db, page_id).await?;
        self.hub.publish(event).await;
        Ok(())
    }

    async fn end(&self, page_id: Uuid) -> AppResult<()> {
        let workspace = repository::page_any(&self.db, page_id)
            .await?
            .map(|page| page.workspace_id.to_string())
            .unwrap_or_default();
        for revoked in subscriptions::revoke_stale(&self.db, page_id).await? {
            self.hub
                .publish(LiveEvent {
                    id: Uuid::now_v7(),
                    occurred_at: OffsetDateTime::now_utc(),
                    recipients: vec![revoked.user_id],
                    cursor: None,
                    payload: Payload::DocSubscriptionEnded(Box::new(DocSubscriptionEndedEvent {
                        page_id: page_id.to_string(),
                        workspace_id: workspace.clone(),
                        reason: revoked.reason,
                        ..Default::default()
                    })),
                })
                .await;
        }
        Ok(())
    }
}
