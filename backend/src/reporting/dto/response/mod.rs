//! Response bodies for the reporting endpoints.

mod board;
mod overview;

pub use board::DateBoardResponse;
pub use overview::{
    DropdownOptionCountResponse, NumberFieldSummaryResponse, OverviewResponse, TimeSummaryResponse,
    UserTimeResponse,
};
