//! Progress of a set of tasks (a sprint's, an epic's), always computed from
//! status categories, never from status names and never entered by hand.
//!
//! The rule is the same everywhere: completed ÷ (all − cancelled). The SQL
//! function `plan_progress` counts the tasks and sums their story points per
//! category; this module turns the counts into percentages.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Tasks (or story points) per status category.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct CategoryCounts {
    pub not_started: i64,
    pub active: i64,
    pub completed: i64,
    pub cancelled: i64,
}

impl CategoryCounts {
    /// Completed ÷ (all − cancelled) in whole percent, rounded down; `None`
    /// when nothing counts (empty, or everything cancelled).
    pub fn percent(self) -> Option<i64> {
        let counted = self.not_started + self.active + self.completed;
        (counted > 0).then(|| self.completed * 100 / counted)
    }

    /// Everything, cancelled included.
    pub fn total(self) -> i64 {
        self.not_started + self.active + self.completed + self.cancelled
    }
}

/// Tasks and story points per status category.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct Progress {
    pub tasks: CategoryCounts,
    pub points: CategoryCounts,
}

/// Per status category, with the resulting percentage.
#[derive(Serialize, ToSchema)]
pub struct CategoryCountsResponse {
    pub not_started: i64,
    pub active: i64,
    pub completed: i64,
    pub cancelled: i64,
    /// `completed ÷ (all − cancelled)` in whole percent, rounded down;
    /// `null` when nothing counts.
    pub percent: Option<i64>,
}

/// Non-archived tasks (subtasks included) and their story points, per
/// status category. Tasks without an estimate add no points.
#[derive(Serialize, ToSchema)]
pub struct ProgressResponse {
    pub tasks: CategoryCountsResponse,
    /// Estimated (all categories) vs. completed points.
    pub points: CategoryCountsResponse,
}

impl From<CategoryCounts> for CategoryCountsResponse {
    fn from(counts: CategoryCounts) -> Self {
        Self {
            not_started: counts.not_started,
            active: counts.active,
            completed: counts.completed,
            cancelled: counts.cancelled,
            percent: counts.percent(),
        }
    }
}

impl From<Progress> for ProgressResponse {
    fn from(progress: Progress) -> Self {
        Self {
            tasks: progress.tasks.into(),
            points: progress.points.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(not_started: i64, active: i64, completed: i64, cancelled: i64) -> CategoryCounts {
        CategoryCounts {
            not_started,
            active,
            completed,
            cancelled,
        }
    }

    #[test]
    fn progress_ignores_cancelled_work_and_rounds_down() {
        assert_eq!(counts(1, 1, 1, 5).percent(), Some(33));
        assert_eq!(counts(0, 0, 2, 1).percent(), Some(100));
        assert_eq!(counts(0, 0, 0, 3).percent(), None);
        assert_eq!(counts(0, 0, 0, 0).percent(), None);
        assert_eq!(counts(1, 2, 3, 4).total(), 10);
    }
}
