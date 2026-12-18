//! The database enforces the dashboard and widget limits even when requests
//! come through the API one at a time.

use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

use crate::common::{TestApp, dashboards, tasks::Board};

#[sqlx::test]
async fn a_dashboard_holds_at_most_fifty_widgets(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let dashboard = dashboards::create(&admin, &board.workspace, "Full", "private", None).await;
    for index in 0..50 {
        dashboards::add(
            &admin,
            &dashboard,
            "note",
            &format!("Note {index}"),
            0,
            dashboards::note("within the limit"),
        )
        .await;
    }
    let overflow = admin
        .post(
            &dashboards::widgets_of(&dashboard),
            json!({
                "kind": "note",
                "title": "One too many",
                "layout": { "x": 0, "y": 0, "width": 4, "height": 3 },
                "configuration": dashboards::note("over the limit"),
            }),
        )
        .await;
    overflow.assert_status(500);
    let detail = admin.get(&dashboards::dashboard(&dashboard)).await;
    assert_eq!(detail.body["widgets"].as_array().unwrap().len(), 50);
}

#[sqlx::test]
async fn a_user_owns_at_most_one_hundred_dashboards_per_workspace(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    for index in 0..100 {
        dashboards::create(
            &admin,
            &board.workspace,
            &format!("Dashboard {index}"),
            "private",
            None,
        )
        .await;
    }
    let overflow = admin
        .post(
            &dashboards::dashboards_of(&board.workspace),
            json!({ "name": "One too many", "visibility": "private", "group_id": null }),
        )
        .await;
    overflow.assert_status(500);
    let listed = admin
        .get(&dashboards::dashboards_of(&board.workspace))
        .await;
    assert_eq!(listed.body.as_array().unwrap().len(), 100);
}
