//! Adds one widget of every saved kind to the test dashboard.

use serde_json::{Value, json};

use crate::common::{Client, dashboards, fields};

use crate::data::setup::Fixture;

pub struct Ids {
    pub category: String,
    pub statuses: String,
    pub workload: String,
    pub time_user: String,
    pub time_epic: String,
    pub number: String,
    pub dropdown: String,
    pub burndown: String,
    pub list: String,
    pub note: String,
}

async fn add(
    client: &Client,
    dashboard: &str,
    kind: &str,
    title: &str,
    configuration: Value,
) -> String {
    dashboards::add(client, dashboard, kind, title, 0, configuration).await
}

pub async fn all(client: &Client, dashboard: &str, fixture: &Fixture) -> Ids {
    let group = dashboards::group_scope(&fixture.board.group);
    Ids {
        category: add(
            client,
            dashboard,
            "status_breakdown",
            "Categories",
            json!({ "kind": "status_breakdown", "scope": group, "group_by": "category" }),
        )
        .await,
        statuses: add(
            client,
            dashboard,
            "status_breakdown",
            "Statuses",
            json!({ "kind": "status_breakdown", "scope": group, "group_by": "status" }),
        )
        .await,
        workload: add(
            client,
            dashboard,
            "workload",
            "Workload",
            json!({ "kind": "workload", "scope": group }),
        )
        .await,
        time_user: add(
            client,
            dashboard,
            "time_tracked",
            "Time by user",
            json!({ "kind": "time_tracked", "scope": group, "group_by": "user" }),
        )
        .await,
        time_epic: add(
            client,
            dashboard,
            "time_tracked",
            "Time by epic",
            json!({ "kind": "time_tracked", "scope": group, "group_by": "epic" }),
        )
        .await,
        number: add(
            client,
            dashboard,
            "custom_field_summary",
            "Effort",
            json!({ "kind": "custom_field_summary", "scope": group,
                    "field_id": fields::id(&fixture.number) }),
        )
        .await,
        dropdown: add(
            client,
            dashboard,
            "custom_field_summary",
            "Area",
            json!({ "kind": "custom_field_summary", "scope": group,
                    "field_id": fields::id(&fixture.dropdown) }),
        )
        .await,
        burndown: add(
            client,
            dashboard,
            "sprint_burndown",
            "Burndown",
            json!({ "kind": "sprint_burndown", "sprint_id": fixture.sprint_id }),
        )
        .await,
        list: add(
            client,
            dashboard,
            "task_list",
            "Done tasks",
            json!({ "kind": "task_list", "group_id": fixture.board.group,
                    "filter": { "status_id": fixture.done },
                    "sort": { "kind": "position" }, "limit": 10 }),
        )
        .await,
        note: add(
            client,
            dashboard,
            "note",
            "Note",
            dashboards::note("Plain text only"),
        )
        .await,
    }
}

/// Every saved widget also answers the single-widget refresh endpoint.
pub async fn check_single(client: &Client, ids: &Ids) {
    for (name, id) in [
        ("category", &ids.category),
        ("statuses", &ids.statuses),
        ("workload", &ids.workload),
        ("time_user", &ids.time_user),
        ("time_epic", &ids.time_epic),
        ("number", &ids.number),
        ("dropdown", &ids.dropdown),
        ("burndown", &ids.burndown),
        ("list", &ids.list),
        ("note", &ids.note),
    ] {
        let single = client.get(&dashboards::widget_data(id)).await;
        assert_eq!(single.status, 200, "widget {name} failed: {}", single.body);
    }
}
