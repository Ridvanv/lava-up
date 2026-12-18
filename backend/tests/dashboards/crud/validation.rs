//! Invalid widget configurations fail at the edge, before values are stored.

use crate::common::{
    Client, TestApp, client::TestResponse, dashboards, fields, sprints, tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::validation;

async fn post_widget(
    client: &Client,
    path: &str,
    kind: &str,
    configuration: Value,
) -> TestResponse {
    client
        .post(
            path,
            json!({
                "kind": kind,
                "title": "Bad",
                "layout": { "x": 0, "y": 0, "width": 4, "height": 3 },
                "configuration": configuration,
            }),
        )
        .await
}

#[sqlx::test]
async fn invalid_configurations_are_rejected_with_field_errors(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let foreign = Board::new(&admin).await;
    foreign.join(&admin, admin_id).await;
    let id = dashboards::create(&admin, &board.workspace, "Checks", "private", None).await;
    let linked = admin
        .post(
            &dashboards::widgets_of(&id),
            json!({
                "kind": "note",
                "title": "Bad note",
                "layout": { "x": 0, "y": 0, "width": 4, "height": 3 },
                "configuration": { "kind": "note", "markdown": "[x](task:WEB-1)" },
            }),
        )
        .await;
    validation(&linked, "configuration.markdown");

    let wrong_kind = post_widget(
        &admin,
        &dashboards::widgets_of(&id),
        "status_breakdown",
        json!({ "kind": "workload", "scope": dashboards::group_scope(&board.group) }),
    )
    .await;
    validation(&wrong_kind, "configuration.kind");

    let foreign_group = post_widget(
        &admin,
        &dashboards::widgets_of(&id),
        "status_breakdown",
        json!({
            "kind": "status_breakdown",
            "scope": dashboards::group_scope(&foreign.group),
            "group_by": "category",
        }),
    )
    .await;
    validation(&foreign_group, "configuration.scope.id");

    let field = fields::create(&admin, &foreign.group, "Score", "number", &[]).await;
    let foreign_field = post_widget(
        &admin,
        &dashboards::widgets_of(&id),
        "custom_field_summary",
        json!({
            "kind": "custom_field_summary",
            "scope": dashboards::group_scope(&board.group),
            "field_id": fields::id(&field),
        }),
    )
    .await;
    validation(&foreign_field, "configuration.field_id");

    let sprint = sprints::create(&admin, &foreign.group, "Foreign", admin_id).await;
    let foreign_sprint = post_widget(
        &admin,
        &dashboards::widgets_of(&id),
        "sprint_burndown",
        json!({ "kind": "sprint_burndown", "sprint_id": sprint }),
    )
    .await;
    validation(&foreign_sprint, "configuration.sprint_id");

    let bad_limit = admin
        .post(
            &dashboards::widgets_of(&id),
            json!({
                "kind": "task_list",
                "title": "Bad limit",
                "layout": { "x": 0, "y": 0, "width": 4, "height": 3 },
                "configuration": {
                    "kind": "task_list", "group_id": board.group,
                    "filter": {}, "sort": { "kind": "position" }, "limit": 0,
                },
            }),
        )
        .await;
    validation(&bad_limit, "configuration.limit");

    let out_of_grid = admin
        .post(
            &dashboards::widgets_of(&id),
            json!({
                "kind": "note",
                "title": "Outside",
                "layout": { "x": 12, "y": 0, "width": 1, "height": 3 },
                "configuration": dashboards::note("no"),
            }),
        )
        .await;
    validation(&out_of_grid, "layout");
}
