//! Bodies of the team endpoints.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    users::model::UserStatus,
};

/// A team with its people.
#[derive(Serialize, ToSchema)]
pub struct TeamResponse {
    pub id: Uuid,
    pub name: String,
    /// Lowercase `#rrggbb`.
    #[schema(example = "#7b68ee")]
    pub color: String,
    pub description: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// How many active lists the team is on.
    pub list_count: i64,
    /// By name.
    pub members: Vec<TeamMemberResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct TeamMemberResponse {
    pub user_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub status: UserStatus,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTeamRequest {
    /// 1 to 60 characters, unique ignoring case.
    #[schema(example = "Frontend")]
    pub name: String,
    /// `#rrggbb`; defaults to purple.
    #[schema(example = "#7b68ee")]
    pub color: Option<String>,
    /// Up to 500 characters.
    pub description: Option<String>,
    /// People to put in the team right away.
    #[serde(default)]
    pub member_ids: Vec<Uuid>,
}

/// Changes only the fields given. A blank `description` clears it.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateTeamRequest {
    pub name: Option<String>,
    pub color: Option<String>,
    pub description: Option<String>,
}

/// Validated team fields.
pub struct TeamFields {
    pub name: Option<String>,
    pub color: Option<String>,
    /// `Some(None)` clears the description.
    pub description: Option<Option<String>>,
}

impl TeamFields {
    pub fn parse(
        name: Option<&str>,
        color: Option<&str>,
        description: Option<&str>,
    ) -> AppResult<Self> {
        let name = name
            .map(|raw| {
                let name = raw.trim();
                if (1..=60).contains(&name.chars().count()) {
                    Ok(name.to_owned())
                } else {
                    Err(AppError::field("name", "must be 1 to 60 characters"))
                }
            })
            .transpose()?;
        let color = color
            .map(|raw| {
                let color = raw.trim().to_ascii_lowercase();
                let valid = color.len() == 7
                    && color.starts_with('#')
                    && color[1..].chars().all(|c| c.is_ascii_hexdigit());
                if valid {
                    Ok(color)
                } else {
                    Err(AppError::field("color", "must be a color like #7b68ee"))
                }
            })
            .transpose()?;
        let description = description
            .map(|raw| {
                let text = raw.trim();
                if text.chars().count() > 500 {
                    Err(AppError::field(
                        "description",
                        "must be at most 500 characters",
                    ))
                } else {
                    Ok((!text.is_empty()).then(|| text.to_owned()))
                }
            })
            .transpose()?;
        Ok(Self {
            name,
            color,
            description,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_trimmed_and_checked() {
        let fields = TeamFields::parse(Some("  Design "), Some("#ABCDEF"), Some("  ")).unwrap();
        assert_eq!(fields.name.as_deref(), Some("Design"));
        assert_eq!(fields.color.as_deref(), Some("#abcdef"));
        assert_eq!(fields.description, Some(None));
        assert!(TeamFields::parse(Some(" "), None, None).is_err());
        assert!(TeamFields::parse(None, Some("red"), None).is_err());
        assert!(TeamFields::parse(None, None, Some(&"x".repeat(501))).is_err());
    }
}
