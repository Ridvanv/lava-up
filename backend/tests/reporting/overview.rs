//! Overviews count every non-archived task, then respect the caller's scope.

use crate::common::{
    TestApp, epics, fields, reporting, sprints, statuses,
    tasks::{self, Board},
    tracking,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

use crate::support::{counts, dropdown_count, number_field};

#[sqlx::test]
async fn overviews_count_subtasks_at_every_level_and_respect_filters(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = statuses::id_of(&workflow, "Done").to_owned();
    let doing = statuses::id_of(&workflow, "In Progress").to_owned();
    // The cancelled category exists; no task needs to be in it.
    statuses::create(&admin, &board.group, "Dropped", "cancelled").await;

    let created = |title: &str, status: &str, points: i64, parent: Option<&str>| {
        json!({ "title": title, "status_id": status, "story_points": points,
                "parent_task_id": parent })
    };
    let parent = tasks::id(
        &tasks::create_with(&admin, &board.group, created("Parent", &done, 5, None)).await,
    );
    let child = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            created("Child", &doing, 3, Some(&parent)),
        )
        .await,
    );
    let grandchild = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            created("Grandchild", &done, 2, Some(&child)),
        )
        .await,
    );
    let other = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            json!({ "title": "Other", "story_points": 8 }),
        )
        .await,
    );
    let outside = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            json!({ "title": "Outside", "story_points": 13 }),
        )
        .await,
    );

    let sprint_id = sprints::create_active(&admin, &board.group, "Sprint 1", developer_id).await;
    admin
        .post(
            &sprints::sprint_tasks(&sprint_id),
            json!({ "task_ids": [parent, other] }),
        )
        .await
        .assert_status(204);
    let epic_id = epics::create(&admin, &board.group, "Checkout").await;
    epics::set(&admin, &parent, Some(&epic_id)).await;

    admin
        .put(&tasks::assignee(&parent, developer_id), json!({}))
        .await
        .assert_status(200);
    admin
        .put(&tracking::estimate(&parent), json!({ "minutes": 60 }))
        .await
        .assert_status(200);
    admin
        .put(&tracking::estimate(&child), json!({ "minutes": 30 }))
        .await
        .assert_status(200);
    tracking::log(&developer, &parent, "2026-11-04T09:00:00Z", 600).await;
    tracking::log(&developer, &child, "2026-11-04T10:00:00Z", 300).await;
    // A running timer does not add to spent time.
    tracking::start(&developer, &outside).await;

    let effort = fields::create(&admin, &board.group, "Effort", "number", &[]).await;
    let area = fields::create(
        &admin,
        &board.group,
        "Area",
        "dropdown",
        &["Backend", "Frontend"],
    )
    .await;
    for (task_id, value) in [(&parent, json!(100)), (&grandchild, json!(20.5))] {
        admin
            .put(
                &fields::value_of(task_id, &fields::id(&effort)),
                json!({ "value": value }),
            )
            .await
            .assert_status(200);
    }
    for (task_id, option) in [
        (&parent, "Backend"),
        (&grandchild, "Backend"),
        (&other, "Frontend"),
    ] {
        admin
            .put(
                &fields::value_of(task_id, &fields::id(&area)),
                json!({ "value": fields::option_id(&area, option) }),
            )
            .await
            .assert_status(200);
    }

    // A group (and a workspace) total includes every task at every depth.
    let group = admin.get(&reporting::group_overview(&board.group)).await;
    group.assert_status(200);
    assert_eq!(group.body["progress"]["tasks"], counts(2, 1, 2, 0, 40));
    assert_eq!(group.body["progress"]["points"], counts(21, 3, 7, 0, 22));
    assert_eq!(group.body["total_tasks"], 5);
    assert_eq!(group.body["unassigned_tasks"], 4);
    assert_eq!(group.body["time"]["estimate_minutes"], 90);
    assert_eq!(group.body["time"]["spent_seconds"], 900);
    assert_eq!(
        group.body["time"]["by_user"],
        json!([{ "user_id": developer_id.to_string(), "user_name": "Test User", "seconds": 900 }])
    );
    assert_eq!(
        number_field(&group.body, "Effort"),
        json!({ "field_id": fields::id(&effort), "name": "Effort",
                "value_count": 1, "sum": 20.5, "average": 20.5 })
    );
    assert_eq!(dropdown_count(&group.body, "Backend"), 1);
    assert_eq!(dropdown_count(&group.body, "Frontend"), 1);
    assert!(group.body["sprint_history"].as_array().unwrap().is_empty());

    let workspace = admin
        .get(&reporting::workspace_overview(&board.workspace))
        .await;
    workspace.assert_status(200);
    assert_eq!(workspace.body["total_tasks"], 5);
    assert_eq!(workspace.body["time"]["spent_seconds"], 900);

    // A sprint excludes only the task left in the backlog.
    let sprint = admin.get(&reporting::sprint_overview(&sprint_id)).await;
    sprint.assert_status(200);
    assert_eq!(sprint.body["progress"]["tasks"], counts(1, 1, 2, 0, 50));
    assert_eq!(sprint.body["total_tasks"], 4);
    assert_eq!(sprint.body["unassigned_tasks"], 3);

    // An epic follows the parent's subtree only.
    let epic = admin.get(&reporting::epic_overview(&epic_id)).await;
    epic.assert_status(200);
    assert_eq!(epic.body["progress"]["tasks"], counts(0, 1, 2, 0, 66));
    assert_eq!(epic.body["total_tasks"], 3);
    assert_eq!(dropdown_count(&epic.body, "Frontend"), 0);

    // Filters narrow one overview without changing the other ones.
    let assigned = admin
        .get(&format!(
            "{}?assignee_id={developer_id}",
            reporting::sprint_overview(&sprint_id)
        ))
        .await;
    assigned.assert_status(200);
    assert_eq!(assigned.body["progress"]["tasks"], counts(0, 0, 1, 0, 100));
    assert_eq!(assigned.body["total_tasks"], 1);
    assert_eq!(assigned.body["time"]["estimate_minutes"], 60);
    assert_eq!(assigned.body["time"]["spent_seconds"], 600);
    assert_eq!(assigned.body["fields"]["numbers"], json!([]));

    let in_sprint = admin
        .get(&format!(
            "{}?sprint_id={sprint_id}",
            reporting::group_overview(&board.group)
        ))
        .await;
    in_sprint.assert_status(200);
    assert_eq!(in_sprint.body["total_tasks"], 4);
    assert_eq!(in_sprint.body["progress"]["tasks"], counts(1, 1, 2, 0, 50));
}
