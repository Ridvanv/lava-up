//! Story point estimates: values from the workspace's point scale.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    workspaces,
};

/// `points` must be one of the workspace's point values (`422`).
pub(super) async fn ensure_on_scale(
    connection: &mut PgConnection,
    workspace_id: Uuid,
    points: i32,
) -> AppResult<()> {
    let scale = workspaces::repository::point_scale(connection, workspace_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if scale.contains(&points) {
        return Ok(());
    }
    let allowed: Vec<String> = scale.iter().map(i32::to_string).collect();
    Err(AppError::field(
        "story_points",
        format!(
            "must be one of the workspace's point values: {}",
            allowed.join(", ")
        ),
    ))
}
