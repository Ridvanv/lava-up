//! A space's workflow: the statuses of all its lists managed in one place.
//!
//! Statuses stay on each list (tasks point at their own list's statuses); the space
//! view groups them by name, ignoring case. Adding a status adds it to every list
//! that lacks it, and editing one edits it in every list that has it. Each list is
//! changed in its own transaction through the per-list rules (locks, limits, cache),
//! so one archived or full list does not block the others.

use std::collections::BTreeMap;

use uuid::Uuid;

use super::{CreateStatus, StatusService, UpdateStatus};
use crate::{
    error::{AppError, AppResult},
    statuses::{
        model::{Status, StatusCategory},
        repository::space,
        values::StatusName,
    },
    workspaces::model::Viewer,
};

/// One status as the space sees it.
pub struct SpaceStatus {
    /// From the list where the status comes first (its earliest position).
    pub name: String,
    pub color: String,
    pub category: StatusCategory,
    pub requires_note: bool,
    /// How many of the space's lists have it.
    pub lists: usize,
}

pub struct SpaceWorkflow {
    pub statuses: Vec<SpaceStatus>,
    pub total_lists: usize,
}

fn category_rank(category: StatusCategory) -> u8 {
    match category {
        StatusCategory::NotStarted => 0,
        StatusCategory::Active => 1,
        StatusCategory::Completed => 2,
        StatusCategory::Cancelled => 3,
    }
}

/// Groups the lists' statuses by name, ordered by stage and then by their usual position.
pub fn merge(rows: Vec<Status>, total_lists: usize) -> SpaceWorkflow {
    let mut by_name: BTreeMap<String, (i32, SpaceStatus)> = BTreeMap::new();
    for row in rows {
        let entry = by_name.entry(row.name.to_lowercase()).or_insert_with(|| {
            (
                row.position,
                SpaceStatus {
                    name: row.name.clone(),
                    color: row.color.clone(),
                    category: row.category,
                    requires_note: row.requires_note,
                    lists: 0,
                },
            )
        });
        entry.1.lists += 1;
        entry.0 = entry.0.min(row.position);
    }
    let mut statuses: Vec<(i32, SpaceStatus)> = by_name.into_values().collect();
    statuses.sort_by(|(left_position, left), (right_position, right)| {
        category_rank(left.category)
            .cmp(&category_rank(right.category))
            .then(left_position.cmp(right_position))
            .then_with(|| left.name.cmp(&right.name))
    });
    SpaceWorkflow {
        statuses: statuses.into_iter().map(|(_, status)| status).collect(),
        total_lists,
    }
}

impl StatusService {
    pub async fn space_workflow(&self, viewer: Viewer, space_id: Uuid) -> AppResult<SpaceWorkflow> {
        let lists = space::lists(&self.db, space_id, viewer.user_id, viewer.sees_all).await?;
        let rows = space::list(&self.db, space_id, viewer.user_id, viewer.sees_all).await?;
        Ok(merge(rows, lists.len()))
    }

    /// Adds the status to every list of the space that does not have it yet.
    pub async fn add_to_space(
        &self,
        viewer: Viewer,
        space_id: Uuid,
        command: CreateStatus,
    ) -> AppResult<SpaceWorkflow> {
        let lists = space::lists(&self.db, space_id, viewer.user_id, viewer.sees_all).await?;
        if lists.is_empty() {
            return Err(AppError::conflict("This space has no lists yet."));
        }
        let wanted = command.name.as_str().to_lowercase();
        let rows = space::list(&self.db, space_id, viewer.user_id, viewer.sees_all).await?;
        for list in lists {
            let has_it = rows
                .iter()
                .any(|row| row.group_id == list && row.name.to_lowercase() == wanted);
            if has_it {
                continue;
            }
            let each = CreateStatus {
                name: command.name.clone(),
                color: command.color.clone(),
                category: command.category,
                requires_note: command.requires_note,
            };
            // A list that cannot take it (archived meanwhile, 50 statuses, or the name
            // archived there) keeps its workflow; the rest still get the status.
            if let Err(error) = self.create(viewer, list, each).await {
                tracing::info!(%error, %list, "status not added to a list of the space");
            }
        }
        self.space_workflow(viewer, space_id).await
    }

    /// Edits the status named `name` in every list of the space that has it.
    pub async fn update_in_space(
        &self,
        viewer: Viewer,
        space_id: Uuid,
        name: &StatusName,
        command: &UpdateStatus,
    ) -> AppResult<SpaceWorkflow> {
        let wanted = name.as_str().to_lowercase();
        let matching: Vec<Uuid> = space::list(&self.db, space_id, viewer.user_id, viewer.sees_all)
            .await?
            .into_iter()
            .filter(|row| row.name.to_lowercase() == wanted)
            .map(|row| row.id)
            .collect();
        if matching.is_empty() {
            return Err(AppError::NotFound);
        }
        for id in matching {
            let each = UpdateStatus {
                name: command.name.clone(),
                color: command.color.clone(),
                category: command.category,
                requires_note: command.requires_note,
                make_default: false,
            };
            self.update(viewer, id, each).await?;
        }
        self.space_workflow(viewer, space_id).await
    }
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::*;

    fn status(group: Uuid, name: &str, category: StatusCategory, position: i32) -> Status {
        Status {
            id: Uuid::now_v7(),
            group_id: group,
            name: name.into(),
            color: "#000000".into(),
            category,
            position,
            is_default: false,
            requires_note: false,
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
            archived_at: None,
        }
    }

    #[test]
    fn statuses_merge_by_name_and_sort_by_stage() {
        let (web, planning) = (Uuid::now_v7(), Uuid::now_v7());
        let workflow = merge(
            vec![
                status(web, "Done", StatusCategory::Completed, 4),
                status(web, "To Do", StatusCategory::NotStarted, 1),
                status(web, "Acceptance", StatusCategory::Active, 6),
                status(planning, "to do", StatusCategory::NotStarted, 1),
                status(planning, "Wrapping up", StatusCategory::Active, 5),
            ],
            2,
        );
        let names: Vec<(&str, usize)> = workflow
            .statuses
            .iter()
            .map(|status| (status.name.as_str(), status.lists))
            .collect();
        assert_eq!(
            names,
            vec![
                ("To Do", 2),
                ("Wrapping up", 1),
                ("Acceptance", 1),
                ("Done", 1)
            ]
        );
        assert_eq!(workflow.total_lists, 2);
    }
}
