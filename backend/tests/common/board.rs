//! Helpers for board tests.

use serde_json::Value;

/// A group's board.
pub fn board_of(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/board")
}

/// `(status name, task_count, points, card titles)` of every column.
pub fn columns(board: &Value) -> Vec<(String, i64, i64, Vec<String>)> {
    board["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|column| {
            let titles = column["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|card| card["title"].as_str().unwrap().to_owned())
                .collect();
            (
                column["status"]["name"].as_str().unwrap().to_owned(),
                column["task_count"].as_i64().unwrap(),
                column["points"].as_i64().unwrap(),
                titles,
            )
        })
        .collect()
}
