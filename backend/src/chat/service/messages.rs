//! Messages, threads and the mention picker.

use uuid::Uuid;

use super::ChatService;
use crate::{
    chat::{
        dto::{
            self, ChatMessageResponse, EditMessageRequest, MentionResultResponse,
            PostMessageRequest,
        },
        model::{Mention, MentionKind},
        repository,
    },
    error::{AppError, AppResult},
    lavaup::live::v1::ChangeKind,
    workspaces::model::Viewer,
};

impl ChatService {
    pub async fn messages(
        &self,
        viewer: Viewer,
        channel_id: Uuid,
        parent_id: Option<Uuid>,
        before: Option<Uuid>,
        limit: Option<i64>,
    ) -> AppResult<Vec<ChatMessageResponse>> {
        self.visible(viewer, channel_id).await?;
        let limit = limit.unwrap_or(50);
        if !(1..=100).contains(&limit) {
            return Err(AppError::field("limit", "must be from 1 to 100"));
        }
        Ok(
            repository::messages(&self.db, channel_id, parent_id, before, limit)
                .await?
                .into_iter()
                .map(Into::into)
                .collect(),
        )
    }

    pub async fn post(
        &self,
        viewer: Viewer,
        channel_id: Uuid,
        body: PostMessageRequest,
    ) -> AppResult<ChatMessageResponse> {
        let channel = self.visible(viewer, channel_id).await?;
        let text = dto::clean_body(&body.body)?;
        let mentions = dto::clean_mentions(body.mentions)?;
        if let Some(parent) = body.parent_id {
            let parent = repository::find_message(&self.db, parent)
                .await?
                .ok_or(AppError::NotFound)?;
            if parent.channel_id != channel_id || parent.parent_id.is_some() {
                return Err(AppError::field(
                    "parent_id",
                    "must be a message in this channel",
                ));
            }
        }
        let id = Uuid::now_v7();
        let mut tx = self.db.begin().await?;
        repository::insert_message(
            &mut *tx,
            id,
            channel_id,
            viewer.user_id,
            body.parent_id,
            &text,
            &mentions,
        )
        .await?;
        repository::mark_read(&mut *tx, channel_id, viewer.user_id).await?;
        tx.commit().await?;
        self.message_changed(&channel, id, ChangeKind::Created)
            .await?;
        self.message(id).await
    }

    /// Posts a message from Lava Up itself in the channel of a space (created with the space).
    /// `None` when the space no longer has its channel.
    pub async fn post_system(
        &self,
        workspace_id: Uuid,
        body: &str,
        mentions: Vec<Mention>,
    ) -> AppResult<Option<Uuid>> {
        let Some(channel_id) = repository::space_channel(&self.db, workspace_id).await? else {
            return Ok(None);
        };
        let channel = repository::find_channel(&self.db, channel_id)
            .await?
            .ok_or(AppError::NotFound)?;
        let text = dto::clean_body(body)?;
        let mentions = dto::clean_mentions(mentions)?;
        let id = Uuid::now_v7();
        repository::insert_system_message(&self.db, id, channel_id, &text, &mentions).await?;
        self.message_changed(&channel, id, ChangeKind::Created)
            .await?;
        Ok(Some(id))
    }

    async fn message(&self, id: Uuid) -> AppResult<ChatMessageResponse> {
        Ok(repository::find_message(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?
            .into())
    }

    async fn own(
        &self,
        viewer: Viewer,
        id: Uuid,
        admin_ok: bool,
    ) -> AppResult<crate::chat::model::ChannelRow> {
        let message = repository::find_message(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let channel = self.visible(viewer, message.channel_id).await?;
        if message.deleted_at.is_some() {
            return Err(AppError::NotFound);
        }
        if message.author_id != Some(viewer.user_id) && !(admin_ok && viewer.sees_all) {
            return Err(AppError::Forbidden);
        }
        Ok(channel)
    }

    pub async fn edit(
        &self,
        viewer: Viewer,
        id: Uuid,
        body: EditMessageRequest,
    ) -> AppResult<ChatMessageResponse> {
        let channel = self.own(viewer, id, false).await?;
        let text = dto::clean_body(&body.body)?;
        let mentions = dto::clean_mentions(body.mentions)?;
        repository::update_message(&self.db, id, &text, &mentions).await?;
        self.message_changed(&channel, id, ChangeKind::Updated)
            .await?;
        self.message(id).await
    }

    pub async fn delete(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let channel = self.own(viewer, id, true).await?;
        repository::delete_message(&self.db, id).await?;
        self.message_changed(&channel, id, ChangeKind::Updated)
            .await
    }

    /// People, tasks, sprints, docs, lists and GitHub refs the viewer can see, for `@`.
    pub async fn mention_search(
        &self,
        viewer: Viewer,
        q: Option<String>,
    ) -> AppResult<Vec<MentionResultResponse>> {
        let q = q.unwrap_or_default();
        let q = q.trim();
        if q.chars().count() > 100 {
            return Err(AppError::field("q", "must be at most 100 characters"));
        }
        let escaped = q
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let pattern = format!("%{escaped}%");
        let rows =
            repository::mentions(&self.db, viewer.user_id, viewer.sees_all, &pattern, 6).await?;
        Ok(rows
            .into_iter()
            .filter_map(|row| {
                let kind = match row.kind.as_str() {
                    "user" => MentionKind::User,
                    "task" => MentionKind::Task,
                    "sprint" => MentionKind::Sprint,
                    "doc" => MentionKind::Doc,
                    "list" => MentionKind::List,
                    "github" => MentionKind::Github,
                    _ => return None,
                };
                Some(MentionResultResponse {
                    kind,
                    reference: row.reference,
                    label: row.label,
                    detail: row.detail,
                    workspace_id: row.workspace_id,
                })
            })
            .collect())
    }
}
