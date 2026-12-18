//! A shared dashboard is computed with each viewer's own group access.

use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

use crate::common::{TestApp, dashboards, groups, tasks};

#[sqlx::test]
async fn shared_data_and_hidden_scopes_follow_each_viewer(db: PgPool) {
    let app = TestApp::new(db);
    let (owner_id, owner) = app.logged_in("owner@example.com", Role::Developer).await;
    let (limited_id, limited) = app.logged_in("limited@example.com", Role::Developer).await;
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = tasks::Board::new(&admin).await;
    board.join(&admin, owner_id).await;
    groups::join_workspace(&admin, &board.workspace, limited_id).await;
    tasks::create(&admin, &board.group, "Visible task").await;

    let dashboard = dashboards::create(&owner, &board.workspace, "Shared", "workspace", None).await;
    let widget = dashboards::add(
        &owner,
        &dashboard,
        "status_breakdown",
        "Scope",
        0,
        json!({ "kind": "status_breakdown",
                "scope": dashboards::workspace_scope(&board.workspace),
                "group_by": "category" }),
    )
    .await;

    let owner_data = owner.get(&dashboards::widget_data(&widget)).await;
    owner_data.assert_status(200);
    assert_eq!(
        owner_data.body["data"]["progress"]["tasks"]["not_started"],
        1
    );
    let limited_data = limited.get(&dashboards::widget_data(&widget)).await;
    limited_data.assert_status(200);
    assert_eq!(
        limited_data.body["data"]["progress"]["tasks"],
        json!({ "not_started": 0, "active": 0, "completed": 0,
                "cancelled": 0, "percent": null })
    );

    let hidden = groups::create(&admin, &board.workspace, "Hidden").await;
    let hidden_widget = dashboards::add(
        &owner,
        &dashboard,
        "workload",
        "Hidden group",
        0,
        json!({ "kind": "workload", "scope": dashboards::group_scope(&hidden) }),
    )
    .await;
    owner
        .get(&dashboards::widget_data(&hidden_widget))
        .await
        .assert_status(404);
}
