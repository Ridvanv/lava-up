//! A space's custom fields: the fields of all its lists managed in one place.
//!
//! Fields stay on each list (values point at their own list's field); the space view
//! groups them by name, ignoring case. Adding a field adds it to every list that lacks
//! it, with the same options, and renaming renames it everywhere. Each list is changed
//! through the per-list rules (locks, limits, cache).

use std::collections::BTreeMap;

use uuid::Uuid;

use super::{CreateField, FieldService};
use crate::{
    error::{AppError, AppResult},
    statuses::repository::space,
    tasks::fields::{
        model::{Field, FieldKind},
        values::FieldName,
    },
    workspaces::model::Viewer,
};

/// One option as the space sees it (the same name in several lists counts once).
pub struct SpaceFieldOption {
    pub name: String,
    pub color: String,
}

pub struct SpaceField {
    pub name: String,
    pub kind: FieldKind,
    pub options: Vec<SpaceFieldOption>,
    /// How many of the space's lists have it.
    pub lists: usize,
}

pub struct SpaceFields {
    pub fields: Vec<SpaceField>,
    pub total_lists: usize,
}

/// Groups the lists' fields by name, keeping the order of their first appearance.
pub fn merge(fields: Vec<Field>, total_lists: usize) -> SpaceFields {
    let mut order: Vec<String> = Vec::new();
    let mut by_name: BTreeMap<String, (i32, SpaceField)> = BTreeMap::new();
    for field in fields {
        let key = field.name.to_lowercase();
        let entry = by_name.entry(key.clone()).or_insert_with(|| {
            order.push(key);
            (
                field.position,
                SpaceField {
                    name: field.name.clone(),
                    kind: field.kind,
                    options: Vec::new(),
                    lists: 0,
                },
            )
        });
        entry.0 = entry.0.min(field.position);
        entry.1.lists += 1;
        for option in field.options {
            let known = entry
                .1
                .options
                .iter()
                .any(|known| known.name.eq_ignore_ascii_case(&option.name));
            if !known {
                entry.1.options.push(SpaceFieldOption {
                    name: option.name,
                    color: option.color,
                });
            }
        }
    }
    let mut merged: Vec<(i32, usize, SpaceField)> = order
        .iter()
        .enumerate()
        .filter_map(|(seen, key)| {
            by_name
                .remove(key)
                .map(|(position, field)| (position, seen, field))
        })
        .collect();
    merged.sort_by_key(|(position, seen, _)| (*position, *seen));
    SpaceFields {
        fields: merged.into_iter().map(|(_, _, field)| field).collect(),
        total_lists,
    }
}

impl FieldService {
    async fn space_lists(&self, viewer: Viewer, space_id: Uuid) -> AppResult<Vec<Uuid>> {
        Ok(space::lists(&self.db, space_id, viewer.user_id, viewer.sees_all).await?)
    }

    async fn fields_of(&self, viewer: Viewer, lists: &[Uuid]) -> AppResult<Vec<Field>> {
        let mut all = Vec::new();
        for list in lists {
            all.extend(self.list(viewer, *list, false).await?);
        }
        Ok(all)
    }

    pub async fn space_fields(&self, viewer: Viewer, space_id: Uuid) -> AppResult<SpaceFields> {
        let lists = self.space_lists(viewer, space_id).await?;
        let fields = self.fields_of(viewer, &lists).await?;
        Ok(merge(fields, lists.len()))
    }

    /// Adds the field to every list of the space that has no field of that name yet.
    pub async fn add_to_space(
        &self,
        viewer: Viewer,
        space_id: Uuid,
        command: CreateField,
    ) -> AppResult<SpaceFields> {
        let lists = self.space_lists(viewer, space_id).await?;
        if lists.is_empty() {
            return Err(AppError::conflict("This space has no lists yet."));
        }
        let wanted = command.name.as_str().to_lowercase();
        for list in &lists {
            let has_it = self
                .list(viewer, *list, false)
                .await?
                .iter()
                .any(|field| field.name.to_lowercase() == wanted);
            if has_it {
                continue;
            }
            let each = CreateField {
                name: command.name.clone(),
                kind: command.kind,
                options: command.options.clone(),
            };
            // A list that cannot take it (50 fields, or the name archived there)
            // keeps its fields; the rest still get the new one.
            if let Err(error) = self.create(viewer, *list, each).await {
                tracing::info!(%error, %list, "field not added to a list of the space");
            }
        }
        self.space_fields(viewer, space_id).await
    }

    /// Renames the field called `name` in every list of the space that has it.
    pub async fn rename_in_space(
        &self,
        viewer: Viewer,
        space_id: Uuid,
        name: &FieldName,
        new_name: &FieldName,
    ) -> AppResult<SpaceFields> {
        let lists = self.space_lists(viewer, space_id).await?;
        let wanted = name.as_str().to_lowercase();
        let matching: Vec<Uuid> = self
            .fields_of(viewer, &lists)
            .await?
            .into_iter()
            .filter(|field| field.name.to_lowercase() == wanted)
            .map(|field| field.id)
            .collect();
        if matching.is_empty() {
            return Err(AppError::NotFound);
        }
        for id in matching {
            self.rename(viewer, id, new_name.clone()).await?;
        }
        self.space_fields(viewer, space_id).await
    }
}
