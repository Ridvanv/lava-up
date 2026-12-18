//! Request bodies of the docs API.

use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    docs::{
        service::{PageEdit, PageMove},
        values::{DocName, PageBody, PageTitle},
    },
    error::{AppError, AppResult},
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateDocRequest {
    /// 1 to 100 characters.
    #[schema(example = "Release notes")]
    pub name: String,
    /// The group the doc belongs to. Leave out for a workspace doc.
    pub group_id: Option<Uuid>,
    /// A sprint of `group_id` the doc belongs to (sprint notes, a retro). Needs `group_id`.
    pub sprint_id: Option<Uuid>,
    /// A folder (project) of the workspace the doc belongs to. Not with `group_id`.
    pub folder_id: Option<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RenameDocRequest {
    pub name: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePageRequest {
    /// 1 to 200 characters.
    pub title: String,
    /// Markdown, up to 200,000 characters. Leave out for an empty page.
    #[serde(default)]
    pub body: String,
    /// The page to nest under. Leave out for a top-level page.
    pub parent_page_id: Option<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdatePageRequest {
    /// The version the edit started from. A different current version is `409`
    /// with the current version in `error.fields`.
    pub version: i32,
    pub title: Option<String>,
    /// Markdown source. Raw HTML and links with other schemes are refused.
    pub body: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MovePageRequest {
    /// The new parent; `null` moves the page to the top level.
    pub parent_page_id: Option<Uuid>,
    /// The sibling the page is placed after; `null` makes it the first.
    pub after_page_id: Option<Uuid>,
}

impl CreateDocRequest {
    pub fn doc_name(&self) -> AppResult<DocName> {
        DocName::parse(&self.name).map_err(|message| AppError::field("name", message))
    }
}

impl RenameDocRequest {
    pub fn doc_name(&self) -> AppResult<DocName> {
        DocName::parse(&self.name).map_err(|message| AppError::field("name", message))
    }
}

impl CreatePageRequest {
    pub fn content(&self) -> AppResult<(PageTitle, PageBody)> {
        let title =
            PageTitle::parse(&self.title).map_err(|message| AppError::field("title", message))?;
        let body =
            PageBody::parse(&self.body).map_err(|message| AppError::field("body", message))?;
        Ok((title, body))
    }
}

impl UpdatePageRequest {
    pub fn into_edit(self) -> AppResult<PageEdit> {
        let title = self
            .title
            .as_deref()
            .map(PageTitle::parse)
            .transpose()
            .map_err(|message| AppError::field("title", message))?;
        let body = self
            .body
            .as_deref()
            .map(PageBody::parse)
            .transpose()
            .map_err(|message| AppError::field("body", message))?;
        Ok(PageEdit {
            version: self.version,
            title,
            body,
        })
    }
}

impl MovePageRequest {
    pub fn into_move(self) -> PageMove {
        PageMove {
            parent_page_id: self.parent_page_id,
            after_page_id: self.after_page_id,
        }
    }
}
