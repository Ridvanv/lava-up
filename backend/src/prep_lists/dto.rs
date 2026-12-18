//! Bodies of the prep list endpoints.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

pub const MAX_STEPS: usize = 30;

/// A prep list with its steps and the projects that start their sprints with it.
#[derive(Serialize, ToSchema)]
pub struct PrepListResponse {
    pub id: Uuid,
    pub name: String,
    /// In order.
    pub steps: Vec<String>,
    /// Active projects (groups) whose new sprints start with this list.
    pub project_ids: Vec<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePrepListRequest {
    /// 1 to 60 characters, unique ignoring case.
    #[schema(example = "Client sprint")]
    pub name: String,
    /// Up to 30 steps of 1 to 200 characters; blank ones are dropped.
    #[serde(default)]
    pub steps: Vec<String>,
    /// Projects whose new sprints should start with this list (taken off any other list).
    #[serde(default)]
    pub project_ids: Vec<Uuid>,
}

/// Changes only the fields given; `steps` and `project_ids` replace the stored ones.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdatePrepListRequest {
    pub name: Option<String>,
    pub steps: Option<Vec<String>>,
    pub project_ids: Option<Vec<Uuid>>,
}

/// Validated prep list fields.
pub struct PrepListFields {
    pub name: Option<String>,
    pub steps: Option<Vec<String>>,
    pub project_ids: Option<Vec<Uuid>>,
}

impl PrepListFields {
    pub fn parse(
        name: Option<&str>,
        steps: Option<&[String]>,
        project_ids: Option<&[Uuid]>,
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
        let steps = steps
            .map(|raw| {
                let steps: Vec<String> = raw
                    .iter()
                    .map(|step| step.trim().to_owned())
                    .filter(|step| !step.is_empty())
                    .collect();
                if steps.len() > MAX_STEPS {
                    Err(AppError::field("steps", "must be at most 30 steps"))
                } else if steps.iter().any(|step| step.chars().count() > 200) {
                    Err(AppError::field(
                        "steps",
                        "each step must be at most 200 characters",
                    ))
                } else {
                    Ok(steps)
                }
            })
            .transpose()?;
        let project_ids = project_ids.map(|ids| {
            let mut ids = ids.to_vec();
            ids.sort_unstable();
            ids.dedup();
            ids
        });
        Ok(Self {
            name,
            steps,
            project_ids,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_trimmed_and_checked() {
        let steps = vec![
            "  Scope  ".to_owned(),
            " ".to_owned(),
            "Kick-off".to_owned(),
        ];
        let id = Uuid::now_v7();
        let fields =
            PrepListFields::parse(Some(" Client sprint "), Some(&steps), Some(&[id, id])).unwrap();
        assert_eq!(fields.name.as_deref(), Some("Client sprint"));
        assert_eq!(
            fields.steps,
            Some(vec!["Scope".to_owned(), "Kick-off".to_owned()])
        );
        assert_eq!(fields.project_ids, Some(vec![id]));
        assert!(PrepListFields::parse(Some("  "), None, None).is_err());
        let many = vec!["step".to_owned(); 31];
        assert!(PrepListFields::parse(None, Some(&many), None).is_err());
        let long = vec!["x".repeat(201)];
        assert!(PrepListFields::parse(None, Some(&long), None).is_err());
    }
}
