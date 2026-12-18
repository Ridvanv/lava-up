//! Condition evaluation on a task read under the rule's group.

use crate::{
    automations::config::{Condition, FieldComparison},
    tasks::{
        fields::model::FieldKind,
        model::{PlainFieldValue, Task},
        values::parse_date,
    },
};

/// Evaluate every condition in rule order. All must hold.
pub(super) fn check(conditions: &[Condition], task: &Task) -> Vec<(Condition, bool)> {
    conditions
        .iter()
        .map(|condition| (condition.clone(), holds(condition, task)))
        .collect()
}

fn holds(condition: &Condition, task: &Task) -> bool {
    match condition {
        Condition::StatusIn {
            statuses,
            categories,
        } => statuses.contains(&task.status_id) || categories.contains(&task.status.category),
        Condition::PriorityIn { priorities } => task
            .priority
            .is_some_and(|priority| priorities.contains(&priority)),
        Condition::HasTag { tag_id } => task.tags.iter().any(|tag| tag.id == *tag_id),
        Condition::AssigneeIncludes { user_id } => task.is_assigned_to(*user_id),
        Condition::Field {
            field_id,
            comparison,
            value,
        } => field(task, *field_id, *comparison, value),
        Condition::Subtask { is_subtask } => task.parent_task_id.is_some() == *is_subtask,
        Condition::Sprint {
            sprint_id: Some(id),
            ..
        } => task.sprint_id == Some(*id),
        Condition::Sprint { in_sprint, .. } => task.sprint_id.is_some() == *in_sprint,
        Condition::TaskIn { task_ids } => task_ids.contains(&task.id),
        // The engine checks the run history before running the actions.
        Condition::OncePerTask => true,
    }
}

fn field(
    task: &Task,
    field_id: uuid::Uuid,
    comparison: FieldComparison,
    expected: &PlainFieldValue,
) -> bool {
    let Some(stored) = task.fields.iter().find(|value| value.field_id == field_id) else {
        return false;
    };
    match comparison {
        FieldComparison::Equals => stored.value == *expected,
        FieldComparison::GreaterThan => ordered(stored.kind, &stored.value, expected, |a, b| a > b),
        FieldComparison::LessThan => ordered(stored.kind, &stored.value, expected, |a, b| a < b),
    }
}

/// Order comparisons are only valid for numeric and date fields; rule save
/// validation enforces this, but an old row must never panic the worker.
fn ordered(
    kind: FieldKind,
    stored: &PlainFieldValue,
    expected: &PlainFieldValue,
    compare: impl FnOnce(f64, f64) -> bool,
) -> bool {
    match (kind, stored, expected) {
        (FieldKind::Number, PlainFieldValue::Number(a), PlainFieldValue::Number(b)) => {
            compare(*a, *b)
        }
        (FieldKind::Date, PlainFieldValue::Text(a), PlainFieldValue::Text(b)) => {
            match (parse_date(a), parse_date(b)) {
                (Ok(a), Ok(b)) => compare(a.to_julian_day() as f64, b.to_julian_day() as f64),
                _ => false,
            }
        }
        _ => false,
    }
}
