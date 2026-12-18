//! SQL for tags. No business rules here.

pub mod applied;
mod tags;

pub use tags::{NAME_UNIQUE_INDEX, count, delete, find, find_by_name, insert, list, update};
