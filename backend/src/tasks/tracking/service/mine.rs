//! The caller's own time across every workspace they can see.

use super::TimeService;
use crate::{
    error::AppResult,
    pagination::PageRequest,
    tasks::tracking::{
        model::{MyTotals, Period, TimeEntry},
        repository::{
            entries::{self, EntryFilter},
            totals,
        },
        values::DayRange,
    },
    workspaces::model::Viewer,
};

impl TimeService {
    /// The caller's entries that started in the date range, oldest first.
    pub async fn my_entries(
        &self,
        viewer: Viewer,
        range: DayRange,
        page: PageRequest,
    ) -> AppResult<Vec<TimeEntry>> {
        let filter = EntryFilter {
            user_id: Some(viewer.user_id),
            days: Some(range),
            ..EntryFilter::default()
        };
        Ok(entries::list(&self.db, Some(viewer), filter, page).await?)
    }

    /// The caller's stopped time in the date range, per day, per week and per task.
    pub async fn my_totals(&self, viewer: Viewer, range: DayRange) -> AppResult<MyTotals> {
        let days = totals::my_spent_by_period(&self.db, viewer, range, Period::Day).await?;
        let weeks = totals::my_spent_by_period(&self.db, viewer, range, Period::Week).await?;
        let tasks = totals::my_spent_by_task(&self.db, viewer, range).await?;
        Ok(MyTotals { days, weeks, tasks })
    }
}
