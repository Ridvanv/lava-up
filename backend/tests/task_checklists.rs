//! Checklists inside tasks: items, one level of nesting, ordering, the
//! task's summary and activity.

mod common;

use common::{
    TestApp,
    checklists::{checklists_of, item, items_of, str_id, text_of},
    tasks::{Board, create, task},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

#[sqlx::test]
async fn checklists_hold_ordered_items_with_one_level_of_nesting(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let task_id = create(&admin, &board.group, "Release").await;

    let created = admin
        .post(&checklists_of(&task_id), json!({ "name": " Steps " }))
        .await;
    created.assert_status(201);
    assert_eq!(created.body["name"], "Steps");
    let list_id = str_id(&created.body);
    let mut added = Value::Null;
    for text in ["Tag", "Build", "Announce"] {
        let response = admin
            .post(&items_of(&list_id), json!({ "text": text }))
            .await;
        response.assert_status(201);
        added = response.body.clone();
    }
    let build = str_id(&added["items"][1]);
    let nested = admin
        .post(
            &items_of(&list_id),
            json!({ "text": "Linux", "parent_item_id": build }),
        )
        .await;
    nested.assert_status(201);
    assert_eq!(text_of(&nested.body["items"]), ["Tag", "Build", "Announce"]);
    assert_eq!(text_of(&nested.body["items"][1]["items"]), ["Linux"]);
    let linux = str_id(&nested.body["items"][1]["items"][0]);

    // One level only, in the same checklist.
    let too_deep = admin
        .post(
            &items_of(&list_id),
            json!({ "text": "Arm", "parent_item_id": linux }),
        )
        .await;
    too_deep.assert_status(422);
    assert!(too_deep.body["error"]["fields"]["parent_item_id"].is_string());
    let long = admin
        .post(&items_of(&list_id), json!({ "text": "x".repeat(501) }))
        .await;
    long.assert_status(422);

    // Ticking off updates the task's summary and is recorded.
    let ticked = admin.patch(&item(&linux), json!({ "done": true })).await;
    ticked.assert_status(200);
    let linux_now = &ticked.body["items"][1]["items"][0];
    assert_eq!(linux_now["done"], true);
    assert!(linux_now["done_at"].is_string());
    let summary = &admin.get(&task(&task_id)).await.body["checklist"];
    assert_eq!(summary, &json!({ "done": 1, "total": 4 }));
    admin
        .patch(&item(&linux), json!({ "done": false }))
        .await
        .assert_status(200);
    let kinds: Vec<String> = sqlx::query_scalar(
        "SELECT kind::text FROM tasks.task_activity WHERE task_id = $1 AND kind::text LIKE 'checklist%'
         ORDER BY id",
    )
    .bind(uuid::Uuid::parse_str(&task_id).unwrap())
    .fetch_all(&app.db)
    .await
    .unwrap();
    assert_eq!(
        kinds,
        ["checklist_item_completed", "checklist_item_reopened"]
    );

    // Ordering items and checklists; incomplete orders are refused.
    let ids: Vec<String> = added["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(str_id)
        .collect();
    let order = format!("/api/v1/checklists/{list_id}/items/order");
    let reordered = admin
        .put(&order, json!({ "item_ids": [&ids[2], &ids[0], &ids[1]] }))
        .await;
    reordered.assert_status(200);
    assert_eq!(
        text_of(&reordered.body["items"]),
        ["Announce", "Tag", "Build"]
    );
    admin
        .put(&order, json!({ "item_ids": [&ids[0]] }))
        .await
        .assert_status(422);
    let second = str_id(
        &admin
            .post(&checklists_of(&task_id), json!({ "name": "QA" }))
            .await
            .body,
    );
    let task_order = format!("{}/order", checklists_of(&task_id));
    let lists = admin
        .put(&task_order, json!({ "checklist_ids": [&second, &list_id] }))
        .await;
    let names: Vec<_> = lists.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|list| &list["name"])
        .collect();
    assert_eq!(names, ["QA", "Steps"]);

    // Deleting an item takes its nested items along; deleting a checklist all of it.
    let without_build = admin.delete(&item(&build)).await;
    assert_eq!(text_of(&without_build.body["items"]), ["Announce", "Tag"]);
    admin
        .patch(
            &format!("/api/v1/checklists/{second}"),
            json!({ "name": "Checks" }),
        )
        .await
        .assert_status(200);
    admin
        .delete(&format!("/api/v1/checklists/{list_id}"))
        .await
        .assert_status(204);
    let left = admin.get(&checklists_of(&task_id)).await;
    assert_eq!(left.body["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        admin.get(&task(&task_id)).await.body["checklist"]["total"],
        0
    );
}
