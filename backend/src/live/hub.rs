//! In-process live-event fan-out.
//!
//! One bounded Tokio broadcast channel per user; one stream per session. The
//! hub never queries Postgres: callers resolve recipients first, so every
//! event already carries the users allowed to see it. Redis pub/sub is the
//! documented path if a later deployment needs more than one instance.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use time::OffsetDateTime;
use tokio::sync::{
    Mutex,
    broadcast::{self, Receiver, Sender},
};
use uuid::Uuid;

use crate::{
    error::AppError,
    lavaup::live::v1::{__buffa::oneof::event_envelope::Payload, ResyncEvent},
    live::model::LiveEvent,
};

/// Bounded fan-out state. A slow subscriber that falls behind receives one
/// resync hint rather than an unbounded backlog.
#[derive(Clone, Default)]
pub struct EventHub {
    state: Arc<HubState>,
}

#[derive(Default)]
struct HubState {
    channels: Mutex<HashMap<Uuid, Sender<LiveEvent>>>,
    sessions: Mutex<HashSet<Uuid>>,
}

impl EventHub {
    /// Starts a stream for a session. A second stream with the same session id
    /// is refused, so reconnects must close the old stream first.
    pub async fn subscribe(
        &self,
        user_id: Uuid,
        session_id: Uuid,
    ) -> Result<Subscription, AppError> {
        if !self.state.sessions.lock().await.insert(session_id) {
            return Err(AppError::conflict(
                "This session already has a live stream.",
            ));
        }
        let mut channels = self.state.channels.lock().await;
        let sender = channels
            .entry(user_id)
            .or_insert_with(|| broadcast::channel(QUEUE_SIZE).0)
            .clone();
        Ok(Subscription {
            state: self.state.clone(),
            user_id,
            session_id,
            receiver: sender.subscribe(),
        })
    }

    /// Publishes an event to everyone in `event.recipients` with an open stream.
    pub async fn publish(&self, event: LiveEvent) {
        let channels = self.state.channels.lock().await;
        for user_id in event.recipients.iter() {
            if let Some(sender) = channels.get(user_id)
                && let Err(error) = sender.send(event.clone())
            {
                tracing::debug!(%user_id, %error, "live event had no receiver");
            }
        }
    }
}

const QUEUE_SIZE: usize = 128;

/// One client's subscription. Dropping it frees the session slot.
pub struct Subscription {
    state: Arc<HubState>,
    user_id: Uuid,
    session_id: Uuid,
    receiver: Receiver<LiveEvent>,
}

impl Subscription {
    /// Reads the next event, turning a broadcast lag into a resync hint.
    pub async fn next(&mut self) -> Option<LiveEvent> {
        match self.receiver.recv().await {
            Ok(event) => Some(event),
            Err(broadcast::error::RecvError::Lagged(skipped)) => {
                tracing::warn!(user_id = %self.user_id, skipped, "live stream lagged");
                Some(LiveEvent {
                    id: Uuid::now_v7(),
                    occurred_at: OffsetDateTime::now_utc(),
                    recipients: Vec::new(),
                    cursor: None,
                    payload: Payload::Resync(Box::new(ResyncEvent {
                        reason: "queue_overflow".into(),
                        ..Default::default()
                    })),
                })
            }
            Err(broadcast::error::RecvError::Closed) => None,
        }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let state = self.state.clone();
        let (user_id, session_id) = (self.user_id, self.session_id);
        tokio::spawn(async move {
            state.sessions.lock().await.remove(&session_id);
            let mut channels = state.channels.lock().await;
            let empty = channels
                .get(&user_id)
                .is_some_and(|sender| sender.receiver_count() == 0);
            if empty {
                channels.remove(&user_id);
            }
        });
    }
}
