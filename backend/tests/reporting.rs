//! Overviews, recorded sprint history, due-date columns and
//! workbook exports. Every number comes from the same task data the REST API
//! already stores; these tests check the agreed counting rules and access.

#[path = "reporting/access.rs"]
mod access;
mod common;
#[path = "reporting/date_board.rs"]
mod date_board;
#[path = "reporting/date_board_pages.rs"]
mod date_board_pages;
#[path = "reporting/export.rs"]
mod export;
#[path = "reporting/history.rs"]
mod history;
#[path = "reporting/overview.rs"]
mod overview;
#[path = "reporting/support.rs"]
mod support;
