use super::model::{Template, TemplateKind};
use serde_json::Value;
use sqlx::PgExecutor;
use uuid::Uuid;

#[allow(
    clippy::too_many_arguments,
    reason = "one argument per stored column or request part"
)]
pub async fn insert(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    workspace_id: Uuid,
    kind: TemplateKind,
    name: &str,
    description: Option<&str>,
    payload: &Value,
    created_by: Option<Uuid>,
) -> Result<Template, sqlx::Error> {
    sqlx::query_file_as!(
        Template,
        "queries/templates/insert.sql",
        id,
        workspace_id,
        kind as TemplateKind,
        name,
        description,
        payload,
        created_by
    )
    .fetch_one(ex)
    .await
}
pub async fn find(ex: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Template>, sqlx::Error> {
    sqlx::query_file_as!(Template, "queries/templates/find.sql", id)
        .fetch_optional(ex)
        .await
}
pub async fn list(
    ex: impl PgExecutor<'_>,
    workspace_id: Uuid,
    kind: Option<TemplateKind>,
    archived: bool,
) -> Result<Vec<Template>, sqlx::Error> {
    sqlx::query_file_as!(
        Template,
        "queries/templates/list.sql",
        workspace_id,
        kind as Option<TemplateKind>,
        archived
    )
    .fetch_all(ex)
    .await
}
pub async fn update(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    name: &str,
    description: Option<&str>,
    payload: &Value,
) -> Result<Template, sqlx::Error> {
    sqlx::query_file_as!(
        Template,
        "queries/templates/update.sql",
        id,
        name,
        description,
        payload
    )
    .fetch_one(ex)
    .await
}
pub async fn set_archived(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<Template, sqlx::Error> {
    sqlx::query_file_as!(Template, "queries/templates/set_archived.sql", id, archived)
        .fetch_one(ex)
        .await
}
pub async fn count_active(ex: impl PgExecutor<'_>, workspace_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/templates/count_active.sql", workspace_id)
        .fetch_one(ex)
        .await
}
