//! Channels, direct messages and membership.

use uuid::Uuid;

use super::ChatService;
use crate::{
    chat::{
        dto::{
            self, ChannelMemberResponse, ChannelResponse, CreateChannelRequest,
            UpdateChannelRequest,
        },
        model::ChannelKind,
        repository::{self, NewChannel},
    },
    error::{AppError, AppResult},
    lavaup::live::v1::ChangeKind,
    workspaces::{self, model::Viewer},
};

impl ChatService {
    pub async fn channels(&self, viewer: Viewer) -> AppResult<Vec<ChannelResponse>> {
        Ok(
            repository::channels(&self.db, viewer.user_id, viewer.sees_all)
                .await?
                .into_iter()
                .map(Into::into)
                .collect(),
        )
    }

    async fn channel(&self, viewer: Viewer, id: Uuid) -> AppResult<ChannelResponse> {
        self.channels(viewer)
            .await?
            .into_iter()
            .find(|channel| channel.id == id)
            .ok_or(AppError::NotFound)
    }

    pub async fn create(
        &self,
        viewer: Viewer,
        body: CreateChannelRequest,
    ) -> AppResult<ChannelResponse> {
        let name = dto::clean_name(&body.name)?;
        let topic = dto::clean_topic(body.topic)?;
        if let Some(space) = body.workspace_id {
            workspaces::repository::find_visible(&self.db, space, viewer.user_id, viewer.sees_all)
                .await?
                .ok_or(AppError::NotFound)?;
        }
        let mut tx = self.db.begin().await?;
        if repository::name_taken(&mut *tx, body.workspace_id, &name, None).await? {
            return Err(AppError::conflict(
                "A channel with this name already exists.",
            ));
        }
        let id = Uuid::now_v7();
        repository::insert_channel(
            &mut *tx,
            NewChannel {
                id,
                kind: ChannelKind::Channel,
                workspace_id: body.workspace_id,
                name: Some(&name),
                topic: topic.as_deref(),
                is_private: body.is_private,
                direct_key: None,
                created_by: viewer.user_id,
            },
        )
        .await?;
        repository::add_member(&mut *tx, id, viewer.user_id).await?;
        for user_id in body.member_ids.iter().take(200) {
            repository::add_member(&mut *tx, id, *user_id).await?;
        }
        tx.commit().await?;
        self.channel(viewer, id).await
    }

    /// The direct conversation with one person, created the first time.
    pub async fn direct(&self, viewer: Viewer, other: Uuid) -> AppResult<ChannelResponse> {
        let (low, high) = if viewer.user_id < other {
            (viewer.user_id, other)
        } else {
            (other, viewer.user_id)
        };
        let key = format!("{low}:{high}");
        if let Some(id) = repository::find_direct(&self.db, &key).await? {
            return self.channel(viewer, id).await;
        }
        let mut tx = self.db.begin().await?;
        let id = Uuid::now_v7();
        repository::insert_channel(
            &mut *tx,
            NewChannel {
                id,
                kind: ChannelKind::Direct,
                workspace_id: None,
                name: None,
                topic: None,
                is_private: true,
                direct_key: Some(&key),
                created_by: viewer.user_id,
            },
        )
        .await?;
        repository::add_member(&mut *tx, id, viewer.user_id).await?;
        if !repository::add_member(&mut *tx, id, other).await? && other != viewer.user_id {
            return Err(AppError::NotFound);
        }
        tx.commit().await?;
        self.channel(viewer, id).await
    }

    pub async fn update(
        &self,
        viewer: Viewer,
        id: Uuid,
        body: UpdateChannelRequest,
    ) -> AppResult<ChannelResponse> {
        let channel = self.visible(viewer, id).await?;
        if channel.kind == ChannelKind::Direct {
            return Err(AppError::conflict("A direct message has no name."));
        }
        let name = dto::clean_name(&body.name)?;
        let topic = dto::clean_topic(body.topic)?;
        if repository::name_taken(&self.db, channel.workspace_id, &name, Some(id)).await? {
            return Err(AppError::conflict(
                "A channel with this name already exists.",
            ));
        }
        repository::update_channel(&self.db, id, &name, topic.as_deref()).await?;
        self.message_changed(&channel, id, ChangeKind::Updated)
            .await?;
        self.channel(viewer, id).await
    }

    /// Only the creator or an admin can archive a channel.
    pub async fn archive(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let channel = self.visible(viewer, id).await?;
        if channel.kind == ChannelKind::Direct {
            return Err(AppError::conflict("A direct message cannot be archived."));
        }
        if channel.created_by != Some(viewer.user_id) && !viewer.sees_all {
            return Err(AppError::Forbidden);
        }
        repository::archive_channel(&self.db, id).await?;
        self.message_changed(&channel, id, ChangeKind::Updated)
            .await
    }

    pub async fn members(&self, viewer: Viewer, id: Uuid) -> AppResult<Vec<ChannelMemberResponse>> {
        self.visible(viewer, id).await?;
        Ok(repository::members(&self.db, id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// Joins a channel yourself, or adds someone to a channel you can see.
    pub async fn add_member(&self, viewer: Viewer, id: Uuid, user_id: Uuid) -> AppResult<()> {
        let channel = self.visible(viewer, id).await?;
        if channel.kind == ChannelKind::Direct {
            return Err(AppError::conflict(
                "A direct message is between two people.",
            ));
        }
        if !repository::add_member(&self.db, id, user_id).await? {
            return Ok(());
        }
        self.message_changed(&channel, id, ChangeKind::Assigned)
            .await
    }

    /// Leaves a channel, or removes someone (creator and admins only).
    pub async fn remove_member(&self, viewer: Viewer, id: Uuid, user_id: Uuid) -> AppResult<()> {
        let channel = self.visible(viewer, id).await?;
        if channel.kind == ChannelKind::Direct {
            return Err(AppError::conflict("You cannot leave a direct message."));
        }
        let allowed = user_id == viewer.user_id
            || channel.created_by == Some(viewer.user_id)
            || viewer.sees_all;
        if !allowed {
            return Err(AppError::Forbidden);
        }
        repository::remove_member(&self.db, id, user_id).await?;
        self.message_changed(&channel, id, ChangeKind::Assigned)
            .await
    }

    pub async fn mark_read(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        self.visible(viewer, id).await?;
        Ok(repository::mark_read(&self.db, id, viewer.user_id).await?)
    }
}
