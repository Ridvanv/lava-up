//! Defining custom fields: kinds, options, names, order, archiving, deleting
//! and permissions. The cached field list is tested in `list_cache`.

mod common;

use common::{
    TestApp,
    fields::{create, field, fields_of, names, option_id},
    tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn managers_define_fields_with_fixed_kinds_and_options(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;

    let points = create(&admin, &board.group, " Points ", "number", &[]).await;
    assert_eq!(points["name"], "Points");
    assert_eq!(points["kind"], "number");
    assert_eq!(points["position"], 1);
    let area = create(
        &admin,
        &board.group,
        "Area",
        "dropdown",
        &["Backend", "Frontend"],
    )
    .await;
    assert_eq!(area["options"][1]["name"], "Frontend");
    assert_eq!(area["options"][0]["color"], "#6b7280");

    // Everyone in the group reads; only statuses.manage defines.
    assert_eq!(
        names(&developer.get(&fields_of(&board.group)).await.body),
        ["Points", "Area"]
    );
    developer
        .post(
            &fields_of(&board.group),
            json!({ "name": "Mine", "kind": "text" }),
        )
        .await
        .assert_status(403);

    // Names unique ignoring case; options only on dropdown/labels; kind fixed.
    let duplicate = admin
        .post(
            &fields_of(&board.group),
            json!({ "name": "points", "kind": "date" }),
        )
        .await;
    duplicate.assert_status(409);
    let with_options = admin
        .post(
            &fields_of(&board.group),
            json!({ "name": "Notes", "kind": "text", "options": [{ "name": "A" }] }),
        )
        .await;
    with_options.assert_status(422);
    admin
        .post(
            &fields_of(&board.group),
            json!({ "name": "Odd", "kind": "colour" }),
        )
        .await
        .assert_status(400);
    let points_id = points["id"].as_str().unwrap();
    admin
        .patch(&field(points_id), json!({ "kind": "text" }))
        .await
        .assert_status(400);
    let kind_change = sqlx::query("UPDATE tasks.custom_fields SET kind = 'text' WHERE id = $1")
        .bind(uuid::Uuid::parse_str(points_id).unwrap())
        .execute(&app.db)
        .await;
    assert!(
        kind_change
            .unwrap_err()
            .to_string()
            .contains("cannot change")
    );

    // Options: add, recolor, reorder, delete; not on a number field.
    let area_id = area["id"].as_str().unwrap();
    let options = format!("{}/options", field(area_id));
    let added = admin
        .post(&options, json!({ "name": "Ops", "color": "#EF4444" }))
        .await;
    added.assert_status(200);
    assert_eq!(added.body["options"][2]["color"], "#ef4444");
    admin
        .post(&options, json!({ "name": "backend" }))
        .await
        .assert_status(409);
    admin
        .post(
            &format!("{}/options", field(points_id)),
            json!({ "name": "X" }),
        )
        .await
        .assert_status(409);
    let ids = [
        option_id(&added.body, "Ops"),
        option_id(&added.body, "Backend"),
        option_id(&added.body, "Frontend"),
    ];
    let reordered = admin
        .put(&format!("{options}/order"), json!({ "option_ids": ids }))
        .await;
    assert_eq!(reordered.body["options"][0]["name"], "Ops");
    admin
        .put(
            &format!("{options}/order"),
            json!({ "option_ids": [&ids[0]] }),
        )
        .await
        .assert_status(422);
    let renamed = admin
        .patch(
            &format!("/api/v1/field-options/{}", ids[0]),
            json!({ "name": "Operations" }),
        )
        .await;
    assert_eq!(renamed.body["options"][0]["name"], "Operations");
    let deleted = admin
        .delete(&format!("/api/v1/field-options/{}", ids[2]))
        .await;
    assert_eq!(deleted.body["options"].as_array().unwrap().len(), 2);

    // Order, archive (hidden, restorable), delete.
    let order = format!("{}/order", fields_of(&board.group));
    let reordered = admin
        .put(&order, json!({ "field_ids": [area_id, points_id] }))
        .await;
    assert_eq!(names(&reordered.body), ["Area", "Points"]);
    admin
        .post(&format!("{}/archive", field(points_id)), json!({}))
        .await
        .assert_status(200);
    assert_eq!(
        names(&admin.get(&fields_of(&board.group)).await.body),
        ["Area"]
    );
    let archived = admin
        .get(&format!("{}?archived=true", fields_of(&board.group)))
        .await;
    assert_eq!(names(&archived.body), ["Points"]);
    admin
        .post(&format!("{}/restore", field(points_id)), json!({}))
        .await
        .assert_status(200);
    admin.delete(&field(area_id)).await.assert_status(204);
    admin.get(&field(area_id)).await.assert_status(404);
    assert_eq!(
        names(&admin.get(&fields_of(&board.group)).await.body),
        ["Points"]
    );
}
