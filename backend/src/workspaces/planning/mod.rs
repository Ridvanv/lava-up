//! Planning (like ClickUp's "Planning" list): each workspace may have one planning list, the
//! overview of the company's work per month and of how much of everyone's capacity it uses.
//!
//! The planning list is an ordinary group, so statuses, assignees, estimates, time tracking and
//! custom fields (such as a sale price) work on its tasks as anywhere else. It is kept out of the
//! list tree (the hierarchy names it separately) and every workspace member is added to it.
//! A task's month is `tasks.planned_month`; a member's capacity is
//! `workspace_members.weekly_capacity_minutes`.

pub mod dto;
pub mod handlers;
pub mod repository;
pub mod service;
