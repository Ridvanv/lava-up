//! Chat: channels, direct messages and messages, delivered live over the one event stream.

mod channels;
mod messages;

use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    chat::{model::ChannelRow, repository},
    error::{AppError, AppResult},
    lavaup::live::v1::{
        __buffa::oneof::event_envelope::Payload, ChangeKind, ChatMessageEvent, ChatTypingEvent,
    },
    live::{EventHub, LiveEvent},
    workspaces::model::Viewer,
};

#[derive(Clone)]
pub struct ChatService {
    db: PgPool,
    hub: EventHub,
}

impl ChatService {
    pub fn new(db: PgPool, hub: EventHub) -> Self {
        Self { db, hub }
    }

    /// The channel, if the viewer may read it; `404` otherwise.
    async fn visible(&self, viewer: Viewer, channel_id: Uuid) -> AppResult<ChannelRow> {
        if !repository::can_view(&self.db, channel_id, viewer.user_id, viewer.sees_all).await? {
            return Err(AppError::NotFound);
        }
        repository::find_channel(&self.db, channel_id)
            .await?
            .ok_or(AppError::NotFound)
    }

    async fn publish(
        &self,
        channel_id: Uuid,
        payload: Payload,
        except: Option<Uuid>,
    ) -> AppResult<()> {
        let recipients = repository::recipients(&self.db, channel_id)
            .await?
            .into_iter()
            .filter(|user_id| Some(*user_id) != except)
            .collect();
        self.hub
            .publish(LiveEvent {
                id: Uuid::now_v7(),
                occurred_at: OffsetDateTime::now_utc(),
                recipients,
                cursor: None,
                payload,
            })
            .await;
        Ok(())
    }

    async fn message_changed(
        &self,
        channel: &ChannelRow,
        message_id: Uuid,
        change: ChangeKind,
    ) -> AppResult<()> {
        let payload = Payload::ChatMessage(Box::new(ChatMessageEvent {
            channel_id: channel.id.to_string(),
            message_id: message_id.to_string(),
            workspace_id: channel
                .workspace_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            change: change.into(),
            ..Default::default()
        }));
        self.publish(channel.id, payload, None).await
    }

    /// Tells the others in the channel that the viewer is typing. Never stored.
    pub async fn typing(&self, viewer: Viewer, channel_id: Uuid) -> AppResult<()> {
        self.visible(viewer, channel_id).await?;
        let payload = Payload::ChatTyping(Box::new(ChatTypingEvent {
            channel_id: channel_id.to_string(),
            user_id: viewer.user_id.to_string(),
            ..Default::default()
        }));
        self.publish(channel_id, payload, Some(viewer.user_id))
            .await
    }
}
