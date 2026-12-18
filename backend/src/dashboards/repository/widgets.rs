//! SQL for saved widgets. Configuration is always bound as the typed enum
//! serialized by `serde_json`; no client object reaches this layer.

use serde_json::Value;
use sqlx::{PgConnection, PgExecutor, types::Json};
use uuid::Uuid;

use crate::dashboards::{
    config::WidgetConfig,
    dto::NewWidget,
    model::{LayoutItem, Widget, WidgetKind, WidgetLayout},
};

/// Every widget of one dashboard, in grid order.
pub async fn of_dashboard(
    executor: impl PgExecutor<'_>,
    dashboard_id: Uuid,
) -> Result<Vec<Widget>, sqlx::Error> {
    sqlx::query_file_as!(
        Widget,
        "queries/dashboards/widgets/of_dashboard.sql",
        dashboard_id,
    )
    .fetch_all(executor)
    .await
}

/// One widget by id, without an access check (the service does that).
pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Widget>, sqlx::Error> {
    sqlx::query_file_as!(Widget, "queries/dashboards/widgets/find.sql", id,)
        .fetch_optional(executor)
        .await
}

pub async fn insert(
    executor: impl PgExecutor<'_>,
    dashboard_id: Uuid,
    widget: NewWidget,
) -> Result<Widget, sqlx::Error> {
    sqlx::query_file_as!(
        Widget,
        "queries/dashboards/widgets/insert.sql",
        dashboard_id,
        widget.kind as WidgetKind,
        widget.title,
        widget.layout.x,
        widget.layout.y,
        widget.layout.width,
        widget.layout.height,
        encode(widget.configuration)?,
    )
    .fetch_one(executor)
    .await
}

/// Replaces all mutable fields of a widget in one statement.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    kind: WidgetKind,
    title: &str,
    layout: WidgetLayout,
    configuration: WidgetConfig,
) -> Result<Widget, sqlx::Error> {
    sqlx::query_file_as!(
        Widget,
        "queries/dashboards/widgets/update.sql",
        id,
        kind as WidgetKind,
        title,
        layout.x,
        layout.y,
        layout.width,
        layout.height,
        encode(configuration)?,
    )
    .fetch_one(executor)
    .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/dashboards/widgets/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Updates one widget's position. The caller has already checked that the id
/// belongs to this dashboard; the `dashboard_id` predicate is a second guard.
pub async fn place(
    connection: &mut PgConnection,
    dashboard_id: Uuid,
    item: &LayoutItem,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/dashboards/widgets/place.sql",
        item.id,
        item.layout.x,
        item.layout.y,
        item.layout.width,
        item.layout.height,
        dashboard_id,
    )
    .execute(&mut *connection)
    .await?;
    Ok(result.rows_affected())
}

/// The typed enum is the only source of stored JSON. Serializing it cannot
/// fail for these variants, but the error is still surfaced as a database
/// encode error rather than a panic.
fn encode(configuration: WidgetConfig) -> Result<Value, sqlx::Error> {
    serde_json::to_value(configuration).map_err(|error| sqlx::Error::Encode(Box::new(error)))
}
