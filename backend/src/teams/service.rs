//! Team use cases. Teams are company-wide, so there is no visibility check beyond the permission
//! the handlers ask for.

use std::collections::HashMap;

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    dto::{TeamFields, TeamMemberResponse, TeamResponse},
    repository::{self, NAME_UNIQUE_INDEX},
};
use crate::{
    db,
    error::{AppError, AppResult},
    users::{self, model::UserStatus},
};

fn name_conflict(error: sqlx::Error) -> AppError {
    if db::is_unique_violation(&error, NAME_UNIQUE_INDEX) {
        AppError::conflict("A team with this name already exists.")
    } else {
        error.into()
    }
}

/// Every team (or only `ids`, in name order), with its people.
pub async fn list(db: &PgPool, ids: Option<&[Uuid]>) -> AppResult<Vec<TeamResponse>> {
    let teams = repository::list(db, ids).await?;
    let team_ids: Vec<Uuid> = teams.iter().map(|team| team.id).collect();
    let mut members: HashMap<Uuid, Vec<TeamMemberResponse>> = HashMap::new();
    for row in repository::members(db, &team_ids).await? {
        members
            .entry(row.team_id)
            .or_default()
            .push(TeamMemberResponse {
                user_id: row.user_id,
                email: row.email,
                display_name: row.display_name,
                status: row.status,
            });
    }
    Ok(teams
        .into_iter()
        .map(|team| TeamResponse {
            members: members.remove(&team.id).unwrap_or_default(),
            id: team.id,
            name: team.name,
            color: team.color,
            description: team.description,
            created_at: team.created_at,
            list_count: team.list_count,
        })
        .collect())
}

/// One team, `404` if there is none.
pub async fn get(db: &PgPool, id: Uuid) -> AppResult<TeamResponse> {
    list(db, Some(&[id])).await?.pop().ok_or(AppError::NotFound)
}

/// `404` for an unknown user, `409` for a deactivated one.
async fn ensure_addable(connection: &mut PgConnection, user_id: Uuid) -> AppResult<()> {
    let user = users::repository::find_by_id(&mut *connection, user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if user.status == UserStatus::Deactivated {
        return Err(AppError::conflict(
            "Deactivated users cannot be added to a team.",
        ));
    }
    Ok(())
}

pub async fn create(
    db: &PgPool,
    actor_id: Uuid,
    fields: TeamFields,
    member_ids: &[Uuid],
) -> AppResult<TeamResponse> {
    let name = fields
        .name
        .ok_or_else(|| AppError::field("name", "is required"))?;
    let color = fields.color.unwrap_or_else(|| "#7b68ee".to_owned());
    let mut transaction = db.begin().await?;
    let id = repository::insert(
        &mut *transaction,
        &name,
        &color,
        fields.description.flatten().as_deref(),
        actor_id,
    )
    .await
    .map_err(name_conflict)?;
    for &user_id in member_ids {
        ensure_addable(&mut transaction, user_id).await?;
        repository::add_member(&mut *transaction, id, user_id, actor_id).await?;
    }
    transaction.commit().await?;
    tracing::info!(team_id = %id, %actor_id, "team created");
    get(db, id).await
}

pub async fn update(db: &PgPool, id: Uuid, fields: TeamFields) -> AppResult<TeamResponse> {
    let found = repository::update(
        db,
        id,
        fields.name.as_deref(),
        fields.color.as_deref(),
        fields.description.as_ref().map(Option::as_deref),
    )
    .await
    .map_err(name_conflict)?;
    if !found {
        return Err(AppError::NotFound);
    }
    get(db, id).await
}

/// Deletes the team: it leaves every list first, taking along whoever was only in through it.
pub async fn delete(db: &PgPool, actor_id: Uuid, id: Uuid) -> AppResult<()> {
    let mut transaction = db.begin().await?;
    repository::unlink_all(&mut *transaction, id).await?;
    if !repository::delete(&mut *transaction, id).await? {
        return Err(AppError::NotFound);
    }
    transaction.commit().await?;
    tracing::info!(team_id = %id, %actor_id, "team deleted");
    Ok(())
}

/// Puts someone in the team (and so in every list the team is on). No-op if they already are.
pub async fn add_member(
    db: &PgPool,
    actor_id: Uuid,
    id: Uuid,
    user_id: Uuid,
) -> AppResult<TeamResponse> {
    let mut transaction = db.begin().await?;
    if !repository::exists(&mut *transaction, id).await? {
        return Err(AppError::NotFound);
    }
    ensure_addable(&mut transaction, user_id).await?;
    repository::add_member(&mut *transaction, id, user_id, actor_id).await?;
    transaction.commit().await?;
    get(db, id).await
}

/// Takes someone out of the team (and out of the team's lists, unless added there directly or
/// through another team).
pub async fn remove_member(db: &PgPool, id: Uuid, user_id: Uuid) -> AppResult<TeamResponse> {
    if !repository::remove_member(db, id, user_id).await? {
        return Err(AppError::NotFound);
    }
    get(db, id).await
}
