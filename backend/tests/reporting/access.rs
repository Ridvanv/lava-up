//! Reporting is private to group members, and every endpoint is documented.

use crate::common::{TestApp, epics, reporting, sprints, tasks::Board};
use lava_up::users::model::Role;
use sqlx::PgPool;

#[sqlx::test]
async fn reporting_is_private_to_group_members_and_fully_documented(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    let (lead_id, _) = app.logged_in("lead@example.com", Role::Developer).await;
    board.join(&admin, lead_id).await;
    let sprint_id = sprints::create(&admin, &board.group, "Sprint", lead_id).await;
    let epic_id = epics::create(&admin, &board.group, "Epic").await;
    let paths = [
        reporting::group_overview(&board.group),
        reporting::workspace_overview(&board.workspace),
        reporting::sprint_overview(&sprint_id),
        reporting::epic_overview(&epic_id),
        reporting::group_xlsx(&board.group),
        reporting::workspace_xlsx(&board.workspace),
        reporting::group_pdf(&board.group),
        reporting::workspace_pdf(&board.workspace),
        format!(
            "{}?from=2026-11-16&to=2026-11-18&bucket=day",
            reporting::date_board(&board.group)
        ),
    ];
    for path in &paths {
        outsider.get(path).await.assert_status(404);
    }
    app.client()
        .get(&reporting::group_overview(&board.group))
        .await
        .assert_status(401);

    // The same caller who may see the group may see all seven endpoints.
    let (member_id, member) = app.logged_in("member@example.com", Role::Developer).await;
    board.join(&admin, member_id).await;
    for path in &paths {
        member.get(path).await.assert_status(200);
    }

    let spec = admin.get("/api/v1/openapi.json").await;
    spec.assert_status(200);
    for path in [
        "/api/v1/groups/{id}/overview",
        "/api/v1/workspaces/{id}/overview",
        "/api/v1/sprints/{id}/overview",
        "/api/v1/epics/{id}/overview",
        "/api/v1/groups/{id}/overview.xlsx",
        "/api/v1/workspaces/{id}/overview.xlsx",
        "/api/v1/groups/{id}/overview.pdf",
        "/api/v1/workspaces/{id}/overview.pdf",
        "/api/v1/groups/{id}/date-board",
    ] {
        let operation = &spec.body["paths"][path]["get"];
        assert_eq!(operation["tags"][0], "reporting", "{path}");
        assert!(operation["responses"]["200"].is_object(), "{path}");
    }
    for schema in [
        "OverviewResponse",
        "TimeSummaryResponse",
        "FieldSummariesResponse",
        "SprintHistoryResponse",
        "DateBoardResponse",
        "DateBucketResponse",
    ] {
        assert!(
            spec.body["components"]["schemas"][schema].is_object(),
            "missing schema {schema}"
        );
    }
    let documented = |path: &str, names: &[&str]| {
        let params = spec.body["paths"][path]["get"]["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|param| param["name"].as_str())
            .collect::<Vec<_>>();
        for name in names {
            assert!(params.contains(name), "missing parameter {name} on {path}");
        }
    };
    documented(
        "/api/v1/groups/{id}/overview",
        &["sprint_id", "epic_id", "assignee_id", "tag_id"],
    );
    documented(
        "/api/v1/groups/{id}/date-board",
        &[
            "from",
            "to",
            "bucket",
            "sprint_id",
            "epic_id",
            "assignee_id",
            "tag_id",
            "include_subtasks",
            "limit",
            "cursor",
        ],
    );
}
