//! Request and response bodies for the users API.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    model::{Role, User, UserStatus},
    repository::UserFilter,
    service::InviteUser,
    values::{DisplayName, Email},
};
use crate::{error::AppResult, pagination::PageRequest, validation::Validator};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct InviteUserRequest {
    #[schema(example = "jane@example.com")]
    pub email: String,
    #[schema(example = "Jane Doe")]
    pub display_name: String,
    pub role: Role,
}

impl InviteUserRequest {
    pub fn into_command(self) -> AppResult<InviteUser> {
        let mut validator = Validator::default();
        let email = validator.check("email", Email::parse(&self.email));
        let display_name = validator.check("display_name", DisplayName::parse(&self.display_name));
        let (Some(email), Some(display_name)) = (email, display_name) else {
            return Err(validator.into_error());
        };
        Ok(InviteUser {
            email,
            display_name,
            role: self.role,
        })
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListUsersQuery {
    pub status: Option<UserStatus>,
    pub role: Option<Role>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

impl ListUsersQuery {
    pub fn into_parts(self) -> AppResult<(UserFilter, PageRequest)> {
        let mut validator = Validator::default();
        let page = PageRequest::parse(self.limit, self.cursor.as_deref(), &mut validator)
            .ok_or_else(|| validator.into_error())?;
        let filter = UserFilter {
            status: self.status,
            role: self.role,
        };
        Ok((filter, page))
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeRoleRequest {
    pub role: Role,
}

/// A user as returned by the API. Never includes credentials or lockout state.
#[derive(Serialize, ToSchema)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub role: Role,
    pub status: UserStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            email: user.email,
            display_name: user.display_name,
            role: user.role,
            status: user.status,
            created_at: user.created_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user_created_at(created_at: OffsetDateTime) -> serde_json::Value {
        let user = UserResponse {
            id: Uuid::nil(),
            email: "jane@example.com".into(),
            display_name: "Jane".into(),
            role: Role::Developer,
            status: UserStatus::Active,
            created_at,
        };
        serde_json::to_value(user).unwrap()["created_at"].clone()
    }

    /// API timestamps are RFC 3339 in UTC, the same text `chrono` produced
    /// before the switch to `time` (Postgres stores microseconds).
    #[test]
    fn timestamps_serialize_as_rfc3339_utc() {
        let whole_second = OffsetDateTime::from_unix_timestamp(1_794_907_815).unwrap();
        assert_eq!(user_created_at(whole_second), "2026-11-17T09:30:15Z");

        let with_micros = whole_second + time::Duration::microseconds(123_456);
        assert_eq!(user_created_at(with_micros), "2026-11-17T09:30:15.123456Z");
    }
}
