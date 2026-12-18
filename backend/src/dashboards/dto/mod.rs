//! Request and response bodies for the dashboards REST API.

mod data;
mod requests;
mod responses;

pub use data::*;
pub use requests::{
    CreateDashboardRequest, CreateWidgetRequest, LayoutRequest, NewDashboard, NewWidget,
    PatchDashboard, PatchDashboardRequest, PatchWidget, PatchWidgetRequest,
};
pub use responses::{DashboardDetailResponse, DashboardResponse, WidgetResponse};
