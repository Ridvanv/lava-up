//! Filtering and sorting task lists by custom fields, with keyset paging.

mod common;

use common::{
    TestApp,
    fields::{create, id, option_id, value_of},
    tasks::{Board, MY_TASKS, all_titles, create as create_task, tasks_of},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

#[sqlx::test]
async fn lists_filter_and_sort_by_custom_fields(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let points = id(&create(&admin, &board.group, "Points", "number", &[]).await);
    let due = id(&create(&admin, &board.group, "Ship", "date", &[]).await);
    let done = id(&create(&admin, &board.group, "Reviewed", "checkbox", &[]).await);
    let area = create(&admin, &board.group, "Area", "dropdown", &["Low", "High"]).await;
    let topics = create(&admin, &board.group, "Topics", "labels", &["Auth", "UI"]).await;
    let note = id(&create(&admin, &board.group, "Note", "text", &[]).await);
    let set = |task: String, field: String, value: Value| {
        let admin = &admin;
        async move {
            admin
                .put(&value_of(&task, &field), json!({ "value": value }))
                .await
                .assert_status(200);
        }
    };
    let rows = [
        (
            "A",
            json!(3),
            json!("2026-12-03"),
            json!(false),
            "High",
            "Auth",
            "Alpha",
        ),
        (
            "B",
            json!(-1.5),
            json!("2026-12-01"),
            json!(true),
            "Low",
            "UI",
            "beta",
        ),
        (
            "C",
            json!(10),
            json!("1999-01-01"),
            json!(true),
            "High",
            "Auth",
            "Gamma",
        ),
    ];
    for (title, number, date, checked, choice, label, text) in rows {
        let task = create_task(&admin, &board.group, title).await;
        set(task.clone(), points.clone(), number).await;
        set(task.clone(), due.clone(), date).await;
        set(task.clone(), done.clone(), checked).await;
        set(task.clone(), id(&area), json!(option_id(&area, choice))).await;
        set(
            task.clone(),
            id(&topics),
            json!([option_id(&topics, label)]),
        )
        .await;
        set(task.clone(), note.clone(), json!(text)).await;
    }
    create_task(&admin, &board.group, "D (no values)").await;
    let path = tasks_of(&board.group);

    // Sorting pages one row at a time without skips; tasks without a value last.
    for (field, expected) in [
        (&points, ["B", "A", "C", "D (no values)"]),
        (&due, ["C", "B", "A", "D (no values)"]),
        (&done, ["A", "B", "C", "D (no values)"]),
        (&id(&area), ["B", "A", "C", "D (no values)"]),
    ] {
        let sorted = format!("{path}?sort=field&sort_field_id={field}");
        assert_eq!(all_titles(&admin, &sorted, 1).await, expected);
    }
    // Reordering a dropdown's options reorders the sort.
    let order = [option_id(&area, "High"), option_id(&area, "Low")];
    admin
        .put(
            &format!("/api/v1/fields/{}/options/order", id(&area)),
            json!({ "option_ids": order }),
        )
        .await
        .assert_status(200);
    let by_area = format!("{path}?sort=field&sort_field_id={}", id(&area));
    assert_eq!(
        all_titles(&admin, &by_area, 1).await,
        ["A", "C", "B", "D (no values)"]
    );

    // Filters: equality by kind, labels by option, or just "has a value".
    for (field, value, expected) in [
        (points.clone(), "10".to_owned(), vec!["C"]),
        (note.clone(), "BETA".to_owned(), vec!["B"]),
        (done.clone(), "true".to_owned(), vec!["B", "C"]),
        (due.clone(), "2026-12-01".to_owned(), vec!["B"]),
        (id(&area), option_id(&area, "High"), vec!["A", "C"]),
        (id(&topics), option_id(&topics, "Auth"), vec!["A", "C"]),
    ] {
        let filtered = format!("{path}?field_id={field}&field_value={value}");
        assert_eq!(all_titles(&admin, &filtered, 50).await, expected, "{value}");
    }
    let has_value = format!("{path}?field_id={points}");
    assert_eq!(all_titles(&admin, &has_value, 50).await, ["A", "B", "C"]);

    // Invalid combinations are refused with field errors.
    let other = Board::new(&admin).await;
    let foreign = id(&create(&admin, &other.group, "Points", "number", &[]).await);
    for (query, field) in [
        ("sort=field".to_owned(), "sort_field_id"),
        (format!("sort=field&sort_field_id={note}"), "sort_field_id"),
        (
            format!("sort=field&sort_field_id={foreign}"),
            "sort_field_id",
        ),
        (format!("field_id={foreign}"), "field_id"),
        (format!("field_id={points}&field_value=many"), "field_value"),
        ("field_value=1".to_owned(), "field_value"),
    ] {
        let refused = admin.get(&format!("{path}?{query}")).await;
        refused.assert_status(422);
        assert!(
            refused.body["error"]["fields"][field].is_string(),
            "{query}"
        );
    }
    admin
        .get(&format!("{MY_TASKS}?sort=field"))
        .await
        .assert_status(422);
}
