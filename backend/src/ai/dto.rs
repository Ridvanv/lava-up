//! Request and response bodies of the AI endpoints.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::model::AiProvider;
use crate::{
    error::{AppError, AppResult},
    settings::dto::SecretState,
};

/// Whether AI features can be used, for everyone (no key details).
#[derive(Debug, Serialize, ToSchema)]
pub struct AiStatusResponse {
    pub configured: bool,
    pub provider: Option<AiProvider>,
    pub model: Option<String>,
}

/// The AI settings, for admins. The API key itself is never returned.
#[derive(Debug, Serialize, ToSchema)]
pub struct AiSettingsResponse {
    pub provider: Option<AiProvider>,
    /// The model every AI request uses, chosen by an admin.
    pub model: Option<String>,
    pub api_key: SecretState,
    pub configured: bool,
}

/// Saves the provider and model. A blank `api_key` keeps the stored key (when the provider is
/// unchanged); `clear_api_key` removes it. There is no default model: AI features stay off
/// until one is chosen, so a key can be saved first and the model picked from its list after.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateAiSettingsRequest {
    pub provider: AiProvider,
    pub model: Option<String>,
    pub api_key: Option<String>,
    #[serde(default)]
    pub clear_api_key: bool,
}

/// Lists the models a key can use. Without `api_key`, the stored key is used (when it belongs to
/// the same provider).
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ListAiModelsRequest {
    pub provider: AiProvider,
    pub api_key: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AiModelsResponse {
    pub models: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AiTestResponse {
    pub ok: bool,
    pub message: String,
}

/// The language a document is written in.
#[derive(Debug, Clone, Copy, Default, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DocumentLanguage {
    #[default]
    Nl,
    En,
}

/// Generates an "opleverdocument" (delivery document) for one list from the work notes of its
/// tasks, saves it as a doc of the list and announces it in the space's channel.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateDeliveryDocumentRequest {
    /// The list (project) the tasks are in.
    pub group_id: Uuid,
    /// Sprints of the list to include.
    #[serde(default)]
    pub sprint_ids: Vec<Uuid>,
    /// Include the list's backlog (tasks in no sprint).
    #[serde(default)]
    pub include_backlog: bool,
    /// Statuses to include; empty means done statuses and statuses that ask for a work note
    /// (like "Acceptance").
    #[serde(default)]
    pub status_ids: Vec<Uuid>,
    /// The doc's name; a name is made up when blank.
    pub title: Option<String>,
    #[serde(default)]
    pub language: DocumentLanguage,
    /// Extra instructions for the writer, such as the audience or sections to add.
    pub instructions: Option<String>,
    /// Post a message about the document in the space's channel.
    #[serde(default = "yes")]
    pub announce: bool,
}

fn yes() -> bool {
    true
}

impl CreateDeliveryDocumentRequest {
    pub fn validate(&self) -> AppResult<()> {
        if self.sprint_ids.is_empty() && !self.include_backlog {
            return Err(AppError::field(
                "sprint_ids",
                "Choose at least one sprint or the backlog.",
            ));
        }
        if self.sprint_ids.len() > 20 || self.status_ids.len() > 50 {
            return Err(AppError::field(
                "sprint_ids",
                "Too many sprints or statuses.",
            ));
        }
        if self
            .instructions
            .as_deref()
            .is_some_and(|text| text.chars().count() > 2000)
        {
            return Err(AppError::field(
                "instructions",
                "Keep instructions under 2000 characters.",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AiRunStatus {
    Running,
    Succeeded,
    Failed,
}

/// One document the AI writes in the background. Poll it until it is no longer `running`.
#[derive(Debug, Serialize, ToSchema)]
pub struct AiRunResponse {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub group_id: Uuid,
    pub list_name: String,
    /// The document's name.
    pub name: String,
    /// The sprints and/or backlog it covers, e.g. "Sprint 4 + backlog".
    pub scope: String,
    pub provider: String,
    pub model: String,
    pub task_count: i32,
    pub status: AiRunStatus,
    /// Why it failed, for the user.
    pub error: Option<String>,
    /// The doc, once written (and while it still exists).
    pub doc_id: Option<Uuid>,
    /// Whether the space's channel got a message about it.
    pub announced: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub finished_at: Option<OffsetDateTime>,
}
