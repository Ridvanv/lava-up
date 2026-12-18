//! The dashboard payload matches the persisted fixture for every widget kind.

use serde_json::{Value, json};

use crate::common::dashboards;

use crate::data::setup::Fixture;

use super::prepare::Ids;

pub fn all(data: &Value, fixture: &Fixture, ids: &Ids) {
    category(data, &ids.category);
    statuses(data, &ids.statuses);
    workload(data, &ids.workload, &fixture.developer_id);
    time(data, &ids.time_user, &ids.time_epic);
    fields(data, &ids.number, &ids.dropdown);
    burndown(data, &ids.burndown);
    list(data, &ids.list, fixture);
    assert_eq!(
        dashboards::computed(data, &ids.note)["data"]["markdown"],
        "Plain text only"
    );
}

fn category(data: &Value, id: &str) {
    let payload = dashboards::computed(data, id)["data"].clone();
    assert_eq!(payload["kind"], "status_breakdown");
    assert_eq!(payload["group_by"], "category");
    assert_eq!(
        payload["progress"]["tasks"],
        json!({ "not_started": 1, "active": 1, "completed": 2,
                "cancelled": 0, "percent": 50 })
    );
    assert_eq!(payload["progress"]["points"]["completed"], 8);
}

fn statuses(data: &Value, id: &str) {
    let rows = dashboards::computed(data, id)["data"]["rows"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .any(|row| row["name"] == "Done" && row["task_count"] == 2 && row["points"] == 8)
    );
    assert!(
        rows.iter().any(|row| row["name"] == "In Progress"
            && row["task_count"] == 1
            && row["points"] == 2)
    );
}

fn workload(data: &Value, id: &str, developer_id: &str) {
    let rows = dashboards::computed(data, id)["data"]["rows"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(rows.len(), 2);
    let assigned = rows
        .iter()
        .find(|row| row["user_id"] == developer_id)
        .unwrap();
    assert_eq!(assigned["open_tasks"], 1);
    assert_eq!(assigned["open_points"], 2);
    let unassigned = rows.iter().find(|row| row["user_id"].is_null()).unwrap();
    assert_eq!(unassigned["open_points"], 8);
}

fn time(data: &Value, user_id: &str, epic_id: &str) {
    let payload = &dashboards::computed(data, user_id)["data"];
    assert_eq!(payload["estimate_minutes"], 90);
    assert_eq!(payload["spent_seconds"], 900);
    assert_eq!(payload["by_user"][0]["seconds"], 900);

    let payload = &dashboards::computed(data, epic_id)["data"];
    assert_eq!(payload["estimate_minutes"], 90);
    assert_eq!(payload["spent_seconds"], 900);
    assert_eq!(payload["by_epic"].as_array().unwrap().len(), 1);
    assert_eq!(payload["by_epic"][0]["name"], "Checkout");
    assert_eq!(payload["by_epic"][0]["seconds"], 900);
}

fn fields(data: &Value, number_id: &str, dropdown_id: &str) {
    let summary = &dashboards::computed(data, number_id)["data"];
    assert_eq!(summary["numbers"].as_array().unwrap().len(), 1);
    assert_eq!(summary["numbers"][0]["value_count"], 2);
    assert_eq!(summary["numbers"][0]["sum"].as_f64().unwrap(), 30.0);
    assert_eq!(summary["numbers"][0]["average"].as_f64().unwrap(), 15.0);
    assert!(summary["dropdowns"].as_array().unwrap().is_empty());

    let summary = &dashboards::computed(data, dropdown_id)["data"];
    assert!(summary["numbers"].as_array().unwrap().is_empty());
    let options = summary["dropdowns"].as_array().unwrap();
    assert_eq!(options.len(), 2);
    assert_eq!(options[0]["option_name"], "Backend");
    assert_eq!(options[0]["count"], 1);
    assert_eq!(options[1]["option_name"], "Frontend");
    assert_eq!(options[1]["count"], 1);
}

fn burndown(data: &Value, id: &str) {
    let series = &dashboards::computed(data, id)["data"];
    assert_eq!(series["total_tasks"], 2);
    assert_eq!(series["total_points"], 8);
    assert_eq!(series["series"].as_array().unwrap().len(), 3);
    assert_eq!(series["series"][0]["remaining_points"], 5);
    assert_eq!(series["series"][2]["remaining_points"], 0);
    assert_eq!(series["series"][2]["completed_tasks"], 2);
}

fn list(data: &Value, id: &str, fixture: &Fixture) {
    let tasks = dashboards::computed(data, id)["data"]["tasks"]
        .as_array()
        .unwrap();
    assert_eq!(tasks.len(), 2);
    assert!(tasks.iter().any(|task| task["id"] == fixture.parent));
    assert!(tasks.iter().any(|task| task["id"] == fixture.child));
}
