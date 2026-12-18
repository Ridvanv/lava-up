//! Shared task data for every widget-kind test. All numbers come from the
//! REST writes below; the dashboard only reads them back.

use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

use crate::common::{
    Client, TestApp, epics, fields, sprints, statuses,
    tasks::{self, Board},
    tracking,
};

pub struct Fixture {
    pub board: Board,
    pub developer_id: String,
    pub done: String,
    pub parent: String,
    pub child: String,
    pub sprint_id: String,
    pub number: Value,
    pub dropdown: Value,
}

pub async fn new(db: PgPool) -> (TestApp, Client, Fixture) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_uuid, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let developer_id = developer_uuid.to_string();
    let board = Board::new(&admin).await;
    board.join(&admin, developer_uuid).await;

    let workflow = statuses::list(&admin, &board.group).await;
    let todo = statuses::id_of(&workflow, "To Do").to_owned();
    let doing = statuses::id_of(&workflow, "In Progress").to_owned();
    let done = statuses::id_of(&workflow, "Done").to_owned();

    let make = |title: &str, status: &str, points: i64, parent: Option<&str>| {
        json!({ "title": title, "status_id": status, "story_points": points,
                "parent_task_id": parent })
    };
    let parent =
        tasks::id(&tasks::create_with(&admin, &board.group, make("Parent", &doing, 5, None)).await);
    let child = tasks::id(
        &tasks::create_with(&admin, &board.group, make("Child", &done, 3, Some(&parent))).await,
    );
    let active =
        tasks::id(&tasks::create_with(&admin, &board.group, make("Active", &doing, 2, None)).await);
    let backlog =
        tasks::id(&tasks::create_with(&admin, &board.group, make("Backlog", &todo, 8, None)).await);
    tasks::assignee_add(&admin, &active, &developer_id).await;

    let today = OffsetDateTime::now_utc().date();
    let start = (today - Duration::days(2)).to_string();
    let end = (today + Duration::days(2)).to_string();
    let response = admin
        .post(
            &sprints::sprints_of(&board.group),
            json!({ "name": "Widget sprint", "start_date": start, "end_date": end,
                    "lead_id": developer_uuid }),
        )
        .await;
    response.assert_status(201);
    let sprint_id = response.body["id"].as_str().unwrap().to_owned();
    admin
        .post(
            &sprints::sprint_tasks(&sprint_id),
            json!({ "task_ids": [&parent] }),
        )
        .await
        .assert_status(204);
    admin
        .patch(&tasks::task(&parent), json!({ "status_id": &done }))
        .await
        .assert_status(200);

    let epic_id = epics::create(&admin, &board.group, "Checkout").await;
    epics::set(&admin, &parent, Some(&epic_id)).await;
    for (task, minutes) in [(&parent, 60), (&child, 30)] {
        admin
            .put(&tracking::estimate(task), json!({ "minutes": minutes }))
            .await
            .assert_status(200);
    }
    tracking::log(&developer, &parent, "2026-11-04T09:00:00Z", 600).await;
    tracking::log(&developer, &child, "2026-11-04T10:00:00Z", 300).await;
    // A running timer must never add to stopped time.
    tracking::start(&developer, &backlog).await;

    let number = fields::create(&admin, &board.group, "Effort", "number", &[]).await;
    let dropdown = fields::create(
        &admin,
        &board.group,
        "Area",
        "dropdown",
        &["Backend", "Frontend"],
    )
    .await;
    for (task, value) in [(&parent, 100.0), (&child, 20.5), (&active, 9.5)] {
        admin
            .put(
                &fields::value_of(task, &fields::id(&number)),
                json!({ "value": value }),
            )
            .await
            .assert_status(200);
    }
    for (task, option) in [
        (&parent, "Backend"),
        (&child, "Backend"),
        (&active, "Frontend"),
    ] {
        admin
            .put(
                &fields::value_of(task, &fields::id(&dropdown)),
                json!({ "value": fields::option_id(&dropdown, option) }),
            )
            .await
            .assert_status(200);
    }

    (
        app,
        admin,
        Fixture {
            board,
            developer_id,
            done,
            parent,
            child,
            sprint_id,
            number,
            dropdown,
        },
    )
}
