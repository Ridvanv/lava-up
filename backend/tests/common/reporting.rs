use serde_json::Value;

/// A group's overview and `.xlsx` download.
pub fn group_overview(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/overview")
}

/// A workspace's overview and `.xlsx` download.
pub fn workspace_overview(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/overview")
}

/// A sprint's or an epic's overview.
pub fn sprint_overview(sprint_id: &str) -> String {
    format!("/api/v1/sprints/{sprint_id}/overview")
}

pub fn epic_overview(epic_id: &str) -> String {
    format!("/api/v1/epics/{epic_id}/overview")
}

/// A group's overview as an `.xlsx` workbook.
pub fn group_xlsx(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/overview.xlsx")
}

/// A workspace's overview as an `.xlsx` workbook.
pub fn workspace_xlsx(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/overview.xlsx")
}

/// A group's overview as a server-rendered PDF.
pub fn group_pdf(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/overview.pdf")
}

/// A workspace's overview as a server-rendered PDF.
pub fn workspace_pdf(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/overview.pdf")
}

/// A group's due-date board.
pub fn date_board(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/date-board")
}

/// `(start, task_count, points, card ids)` of each bucket.
pub fn buckets(board: &Value) -> Vec<(String, i64, i64, Vec<String>)> {
    board["buckets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|bucket| {
            let ids = bucket["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|task| task["id"].as_str().unwrap().to_owned())
                .collect();
            (
                bucket["start"].as_str().unwrap().to_owned(),
                bucket["task_count"].as_i64().unwrap(),
                bucket["points"].as_i64().unwrap(),
                ids,
            )
        })
        .collect()
}
