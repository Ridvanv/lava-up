//! Filtering, sorting and paging task lists, manual order, and task tags.

mod common;

use common::{
    TestApp, statuses,
    tasks::{Board, all_titles, create, create_with, id, task, task_tag, tasks_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn every_sort_pages_without_skipping_or_repeating(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    for (title, priority, start, due) in [
        ("A", json!("low"), json!("2026-11-03"), json!(null)),
        ("B", json!(null), json!(null), json!("2026-11-10")),
        (
            "C",
            json!("urgent"),
            json!("2026-11-01"),
            json!("2026-11-05"),
        ),
        ("D", json!("low"), json!("1969-12-31"), json!("2026-11-05")),
    ] {
        create_with(
            &admin,
            &board.group,
            json!({ "title": title, "priority": priority, "start_date": start, "due_date": due }),
        )
        .await;
    }
    let path = tasks_of(&board.group);
    for (sort, expected) in [
        ("position", ["A", "B", "C", "D"]),
        ("created", ["A", "B", "C", "D"]),
        ("due_date", ["C", "D", "B", "A"]),
        ("start_date", ["D", "C", "A", "B"]),
        ("priority", ["C", "A", "D", "B"]),
    ] {
        let sorted = format!("{path}?sort={sort}");
        assert_eq!(all_titles(&admin, &sorted, 1).await, expected, "{sort}");
    }

    // A cursor only continues the sort it came from.
    let first_page = admin.get(&format!("{path}?sort=due_date&limit=1")).await;
    let cursor = first_page.body["next_cursor"].as_str().unwrap();
    admin
        .get(&format!("{path}?sort=priority&cursor={cursor}"))
        .await
        .assert_status(422);
    admin
        .get(&format!("{path}?sort=title"))
        .await
        .assert_status(400);
}

#[sqlx::test]
async fn lists_filter_by_status_priority_dates_parent_and_tag(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let doing = statuses::id_of(&workflow, "In Progress");
    let parent = create(&admin, &board.group, "Parent").await;
    create_with(
        &admin,
        &board.group,
        json!({ "title": "Child", "parent_task_id": parent, "status_id": doing }),
    )
    .await;
    let urgent = create_with(
        &admin,
        &board.group,
        json!({ "title": "Urgent", "priority": "urgent", "due_date": "2026-11-25" }),
    )
    .await;
    let bug = common::tags::create(&admin, &board.workspace, "Bug").await;
    admin
        .put(&task_tag(&id(&urgent), &bug), json!({}))
        .await
        .assert_status(200);

    let path = tasks_of(&board.group);
    for (query, expected) in [
        (format!("status_id={doing}"), vec!["Child"]),
        ("priority=urgent".into(), vec!["Urgent"]),
        (
            "due_from=2026-11-20&due_to=2026-11-30".into(),
            vec!["Urgent"],
        ),
        ("due_to=2026-11-01".into(), vec![]),
        ("top_level=true".into(), vec!["Parent", "Urgent"]),
        (format!("parent_task_id={parent}"), vec!["Child"]),
        (format!("tag_id={bug}"), vec!["Urgent"]),
    ] {
        let listed = all_titles(&admin, &format!("{path}?{query}"), 50).await;
        assert_eq!(listed, expected, "{query}");
    }
    let invalid = admin
        .get(&format!(
            "{path}?top_level=true&parent_task_id={parent}&due_from=2026-12-01&due_to=2026-11-01"
        ))
        .await;
    invalid.assert_status(422);
    let fields = &invalid.body["error"]["fields"];
    assert!(
        fields["top_level"].is_string() && fields["due_to"].is_string(),
        "{fields}"
    );

    // Tags: at most once each, and deleting a tag takes it off the task.
    let tagged = admin.put(&task_tag(&id(&urgent), &bug), json!({})).await;
    assert_eq!(common::tags::names(&tagged.body["tags"]), ["Bug"]);
    let other = Board::new(&admin).await;
    let foreign = common::tags::create(&admin, &other.workspace, "Foreign").await;
    admin
        .put(&task_tag(&id(&urgent), &foreign), json!({}))
        .await
        .assert_status(404);
    admin
        .delete(&common::tags::tag(&bug))
        .await
        .assert_status(204);
    assert_eq!(admin.get(&task(&id(&urgent))).await.body["tags"], json!([]));
}

#[sqlx::test]
async fn tasks_are_reordered_among_their_siblings(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let first = create(&admin, &board.group, "First").await;
    let second = create(&admin, &board.group, "Second").await;
    let third = create(&admin, &board.group, "Third").await;
    let child = id(&create_with(
        &admin,
        &board.group,
        json!({ "title": "Child", "parent_task_id": first }),
    )
    .await);
    let position = |id: &str| format!("{}/position", task(id));
    let top_level = format!("{}?top_level=true", tasks_of(&board.group));

    admin
        .put(&position(&third), json!({ "after_id": first }))
        .await
        .assert_status(200);
    assert_eq!(
        all_titles(&admin, &top_level, 50).await,
        ["First", "Third", "Second"]
    );
    admin
        .put(&position(&second), json!({}))
        .await
        .assert_status(200);
    assert_eq!(
        all_titles(&admin, &top_level, 50).await,
        ["Second", "First", "Third"]
    );

    // With no gap left, the siblings are renumbered and the move still works.
    sqlx::query("UPDATE tasks.tasks SET position = 1 + (number - 1) WHERE parent_task_id IS NULL")
        .execute(&app.db)
        .await
        .unwrap();
    admin
        .put(&position(&third), json!({ "after_id": first }))
        .await
        .assert_status(200);
    assert_eq!(
        all_titles(&admin, &top_level, 50).await,
        ["First", "Third", "Second"]
    );

    // Only siblings can be the anchor.
    for anchor in [&child, &third] {
        let refused = admin
            .put(&position(&third), json!({ "after_id": anchor }))
            .await;
        refused.assert_status(422);
        assert!(refused.body["error"]["fields"]["after_id"].is_string());
    }
}
