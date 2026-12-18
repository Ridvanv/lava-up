//! Subscribe, state-vector sync, close and explicit version save.

use uuid::Uuid;

use crate::{
    docs::realtime::{crdt, repository, subscriptions},
    error::AppResult,
    workspaces::model::Viewer,
};

use super::DocRealtimeService;

impl DocRealtimeService {
    /// Opens a connection and returns enough state to start a Yjs sync.
    pub async fn subscribe(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        connection_id: Uuid,
    ) -> AppResult<Subscribed> {
        let context = self.live_page(page_id, viewer.user_id).await?;
        subscriptions::open(
            &self.db,
            page_id,
            context.workspace_id,
            viewer.user_id,
            connection_id,
        )
        .await?;
        let mut state = repository::state(&self.db, page_id).await?;
        if state.sequence == 0 {
            let page = self.docs.get_page(viewer, page_id).await?;
            let seed = crdt::seed(&page.body)?;
            state.sequence =
                repository::seed(&self.db, page_id, context.workspace_id, seed).await?;
            // Another subscriber may have seeded between our read and insert;
            // reload so both clients receive the winning first update.
            state = repository::state(&self.db, page_id).await?;
        }
        let missing = crdt::missing(
            state.snapshot.as_deref(),
            &state.updates,
            &crdt::empty_state_vector(),
        )?;
        Ok(Subscribed {
            sequence: state.sequence,
            state_vector: missing.state_vector,
        })
    }

    /// Sends the updates the caller's state vector is missing.
    pub async fn sync(
        &self,
        viewer: Viewer,
        page_id: Uuid,
        connection_id: Uuid,
        client_vector: &[u8],
    ) -> AppResult<Synced> {
        let context = self.live_page(page_id, viewer.user_id).await?;
        subscriptions::open(
            &self.db,
            page_id,
            context.workspace_id,
            viewer.user_id,
            connection_id,
        )
        .await?;
        let state = repository::state(&self.db, page_id).await?;
        let missing = crdt::missing(state.snapshot.as_deref(), &state.updates, client_vector)?;
        Ok(Synced {
            sequence: state.sequence,
            update: missing.update,
            state_vector: missing.state_vector,
        })
    }

    /// Closes one editor connection. Closing an already-closed one is a no-op.
    pub async fn unsubscribe(
        &self,
        user_id: Uuid,
        page_id: Uuid,
        connection_id: Uuid,
    ) -> AppResult<()> {
        subscriptions::close(&self.db, page_id, user_id, connection_id).await
    }

    /// Writes a revision of the currently merged Markdown body now.
    pub async fn save_version(&self, viewer: Viewer, page_id: Uuid) -> AppResult<i32> {
        self.live_page(page_id, viewer.user_id).await?;
        let state = repository::state(&self.db, page_id).await?;
        let (_merged, body) = crdt::merged(state.snapshot.as_deref(), &state.updates)?;
        self.docs
            .save_coedited_version(viewer, page_id, &body)
            .await
    }
}

/// Starting state returned by `DocSubscribe`.
pub struct Subscribed {
    pub sequence: i64,
    pub state_vector: Vec<u8>,
}

/// Missing updates returned by `DocSync`.
pub struct Synced {
    pub sequence: i64,
    pub update: Vec<u8>,
    pub state_vector: Vec<u8>,
}
