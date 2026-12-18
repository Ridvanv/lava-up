//! Creating, updating, arranging, archiving and deleting a saved dashboard.

use crate::common::{TestApp, dashboards, tasks::Board};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

use super::validation;

#[sqlx::test]
async fn dashboard_lifecycle_and_widget_writes(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;

    let empty = admin
        .get(&dashboards::dashboards_of(&board.workspace))
        .await;
    empty.assert_status(200);
    assert_eq!(empty.body, json!([]));

    let id = dashboards::create(&admin, &board.workspace, "Sprint board", "private", None).await;
    let created = admin.get(&dashboards::dashboard(&id)).await;
    created.assert_status(200);
    assert_eq!(created.body["name"], "Sprint board");
    assert_eq!(created.body["visibility"], "private");
    assert!(created.body["group_id"].is_null());
    assert!(created.body["archived_at"].is_null());

    let patched = admin
        .patch(
            &dashboards::dashboard(&id),
            json!({ "name": "Team board", "visibility": "workspace" }),
        )
        .await;
    patched.assert_status(200);
    assert_eq!(patched.body["name"], "Team board");
    assert_eq!(patched.body["visibility"], "workspace");

    let first = dashboards::add(&admin, &id, "note", "Notes", 0, dashboards::note("hello")).await;
    let second = dashboards::add(&admin, &id, "note", "More", 4, dashboards::note("world")).await;
    let detail = admin.get(&dashboards::dashboard(&id)).await;
    assert_eq!(
        dashboards::saved_ids(&detail.body),
        [first.clone(), second.clone()]
    );

    let changed = admin
        .patch(
            &dashboards::widget(&first),
            json!({ "title": "Renamed", "configuration": dashboards::note("edited") }),
        )
        .await;
    changed.assert_status(200);
    assert_eq!(changed.body["title"], "Renamed");
    assert_eq!(changed.body["configuration"]["markdown"], "edited");

    let laid_out = admin
        .put(
            &dashboards::layout(&id),
            json!({ "widgets": [
                { "id": second, "x": 8, "y": 1, "width": 4, "height": 2 },
                { "id": first, "x": 0, "y": 0, "width": 8, "height": 2 },
            ] }),
        )
        .await;
    laid_out.assert_status(200);
    assert_eq!(
        dashboards::saved_ids(&laid_out.body),
        [first.clone(), second.clone()]
    );
    assert_eq!(laid_out.body[1]["layout"]["x"], 8);

    let partial = admin
        .put(
            &dashboards::layout(&id),
            json!({ "widgets": [
                { "id": first, "x": 0, "y": 0, "width": 4, "height": 2 },
            ] }),
        )
        .await;
    validation(&partial, "widgets");

    admin
        .delete(&dashboards::widget(&second))
        .await
        .assert_status(204);
    admin
        .get(&dashboards::widget_data(&second))
        .await
        .assert_status(404);

    admin
        .post(&dashboards::archive(&id), json!({}))
        .await
        .assert_status(204);
    let listed = admin
        .get(&dashboards::dashboards_of(&board.workspace))
        .await;
    assert_eq!(listed.body, json!([]));
    admin
        .get(&dashboards::dashboard(&id))
        .await
        .assert_status(200);
    admin
        .post(&dashboards::restore(&id), json!({}))
        .await
        .assert_status(204);
    admin
        .get(&dashboards::dashboard(&id))
        .await
        .assert_status(200);
    admin
        .delete(&dashboards::dashboard(&id))
        .await
        .assert_status(204);
    admin
        .get(&dashboards::dashboard(&id))
        .await
        .assert_status(404);
}
