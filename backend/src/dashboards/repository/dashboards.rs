//! SQL for saved dashboards. Reads express the visibility rule; the service
//! owns the owner/admin edit rule.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::dashboards::model::{Dashboard, DashboardVisibility};

/// Insert a dashboard owned by the caller. Database limits do the rest.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    owner_id: Uuid,
    name: &str,
    visibility: DashboardVisibility,
    group_id: Option<Uuid>,
) -> Result<Dashboard, sqlx::Error> {
    sqlx::query_file_as!(
        Dashboard,
        "queries/dashboards/dashboards/insert.sql",
        workspace_id,
        owner_id,
        name,
        visibility as DashboardVisibility,
        group_id,
    )
    .fetch_one(executor)
    .await
}

/// A dashboard by id, whether archived or not.
pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Dashboard>, sqlx::Error> {
    sqlx::query_file_as!(Dashboard, "queries/dashboards/dashboards/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// The dashboard if this viewer may read it: owner, admin, workspace share,
/// or a group the viewer belongs to. Archived dashboards stay readable by
/// those users so an owner can restore one.
pub async fn find_visible(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Option<Dashboard>, sqlx::Error> {
    sqlx::query_file_as!(
        Dashboard,
        "queries/dashboards/dashboards/find_visible.sql",
        id,
        user_id,
        sees_all,
    )
    .fetch_optional(executor)
    .await
}

/// Active dashboards of a workspace that the viewer may read, newest first.
pub async fn list_visible(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Vec<Dashboard>, sqlx::Error> {
    sqlx::query_file_as!(
        Dashboard,
        "queries/dashboards/dashboards/list_visible.sql",
        workspace_id,
        user_id,
        sees_all,
    )
    .fetch_all(executor)
    .await
}

/// Replaces the mutable fields of a dashboard in one statement.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: &str,
    visibility: DashboardVisibility,
    group_id: Option<Uuid>,
) -> Result<Dashboard, sqlx::Error> {
    sqlx::query_file_as!(
        Dashboard,
        "queries/dashboards/dashboards/update.sql",
        id,
        name,
        visibility as DashboardVisibility,
        group_id,
    )
    .fetch_one(executor)
    .await
}

pub async fn archive(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/dashboards/dashboards/archive.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn restore(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/dashboards/dashboards/restore.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Deletes a dashboard and, by cascade, all of its widgets.
pub async fn delete(connection: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/dashboards/dashboards/delete.sql", id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}
