//! OneDrive and per-space GitHub settings, and the integration audit actions.

mod common;

use common::{TestApp, workspaces};
use lava_up::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    users::model::Role,
};
use serde_json::json;
use sqlx::PgPool;

const INTEGRATIONS: &str = "/api/v1/admin/integrations";
const ONEDRIVE: &str = "/api/v1/admin/integrations/onedrive";

#[sqlx::test]
async fn onedrive_needs_a_valid_key_and_reports_its_schedule(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;

    admin
        .put(ONEDRIVE, json!({ "encryption_key": "too-short" }))
        .await
        .assert_status(422);
    admin
        .put(ONEDRIVE, json!({ "interval_hours": 1000 }))
        .await
        .assert_status(422);
    admin
        .put(ONEDRIVE, json!({ "folder": "Backups" }))
        .await
        .assert_status(422);

    let key = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
    admin
        .put(
            ONEDRIVE,
            json!({ "access_token": "graph-token-9876", "encryption_key": key, "folder": "/Backups/Acme", "interval_hours": 12 }),
        )
        .await
        .assert_status(204);

    let body = admin.get(INTEGRATIONS).await.body;
    let onedrive = &body["onedrive"];
    assert_eq!(onedrive["connected"], true);
    assert_eq!(onedrive["access_token"]["hint"], "9876");
    assert_eq!(onedrive["encryption_key"]["set"], true);
    assert_eq!(onedrive["folder"], "/Backups/Acme");
    assert_eq!(onedrive["interval_hours"], 12);
    assert!(!body.to_string().contains(key));
    assert!(app.state.onedrive_backup.is_configured().await.unwrap());
    assert_eq!(
        app.state.onedrive_backup.interval_hours().await.unwrap(),
        12
    );

    admin.delete(ONEDRIVE).await.assert_status(204);
    assert!(!app.state.onedrive_backup.is_configured().await.unwrap());
    assert_eq!(app.state.onedrive_backup.interval_hours().await.unwrap(), 0);
}

#[sqlx::test]
async fn spaces_can_use_their_own_repository(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (_, dev) = app.logged_in("dev@example.com", Role::Developer).await;
    let space = workspaces::create(&admin, "Engineering").await;
    let path = format!("/api/v1/workspaces/{space}/github-repo");

    dev.put(&path, json!({ "repo_owner": "acme", "repo_name": "api" }))
        .await
        .assert_status(403);
    admin
        .put(
            &path,
            json!({ "repo_owner": "acme", "repo_name": "bad name" }),
        )
        .await
        .assert_status(422);
    admin
        .put(
            &format!("/api/v1/workspaces/{}/github-repo", uuid::Uuid::now_v7()),
            json!({ "repo_owner": "acme", "repo_name": "api" }),
        )
        .await
        .assert_status(404);
    admin
        .put(&path, json!({ "repo_owner": "acme", "repo_name": "api" }))
        .await
        .assert_status(204);

    let repos = &admin.get(INTEGRATIONS).await.body["github"]["space_repos"];
    assert_eq!(repos[0]["workspace_name"], "Engineering");
    assert_eq!(repos[0]["repo_name"], "api");
    let id = space.parse().unwrap();
    assert_eq!(
        app.state.settings.space_repo(id).await.unwrap(),
        Some(("acme".to_owned(), "api".to_owned()))
    );

    admin.delete(&path).await.assert_status(204);
    assert_eq!(app.state.settings.space_repo(id).await.unwrap(), None);
}

/// The GitHub and OneDrive actions are stored under the database's own spelling.
#[sqlx::test]
async fn integration_audit_actions_match_the_database_enum(db: PgPool) {
    for action in [
        AuditAction::GitHubBranchLinked,
        AuditAction::GitHubBranchUnlinked,
        AuditAction::GitHubBranchCreated,
        AuditAction::GitHubWebhookReceived,
        AuditAction::OneDriveBackupStarted,
        AuditAction::OneDriveBackupCompleted,
        AuditAction::OneDriveBackupFailed,
        AuditAction::IntegrationSettingsUpdated,
    ] {
        audit::repository::record(
            &db,
            &NewAuditEvent::instance(AuditContext::system(), action),
        )
        .await
        .unwrap();
    }
    let stored: Vec<String> =
        sqlx::query_scalar("SELECT action::text FROM ops.audit_events ORDER BY action::text")
            .fetch_all(&db)
            .await
            .unwrap();
    assert!(stored.contains(&"github_webhook_received".to_owned()));
    assert!(stored.contains(&"onedrive_backup_started".to_owned()));
}
