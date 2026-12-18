//! Background cleanup removes stale data and keeps everything still in use.

mod common;

use common::{
    TestApp, automations as api,
    tasks::{self, Board},
};
use lava_up::{maintenance, users::model::Role};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test]
async fn cleanup_deletes_only_stale_sessions_tokens_and_challenges(db: PgPool) {
    let app = TestApp::new(db.clone());
    let (user_id, _client) = app.logged_in("dev@example.com", Role::Developer).await;

    // A second login whose refresh token expired two days ago (should be deleted).
    let (_, old) = app.logged_in("old@example.com", Role::Developer).await;
    drop(old);
    sqlx::query!(
        "UPDATE auth.sessions SET created_at = now() - interval '10 days',
                             expires_at = now() - interval '9 days',
                             refresh_expires_at = now() - interval '2 days',
                             family_expires_at = now() - interval '2 days'
         WHERE user_id <> $1",
        user_id
    )
    .execute(&db)
    .await
    .unwrap();

    // One token used long ago (deleted) and one still valid (kept).
    sqlx::query!(
        "INSERT INTO auth.user_tokens (user_id, purpose, token_hash, created_at, expires_at, used_at)
         VALUES ($1, 'password_reset', decode(repeat('aa', 32), 'hex'),
                 now() - interval '3 days', now() - interval '2 days', now() - interval '2 days'),
                ($1, 'password_reset', decode(repeat('bb', 32), 'hex'),
                 now(), now() + interval '30 minutes', NULL)",
        user_id
    )
    .execute(&db)
    .await
    .unwrap();

    // One pending 2FA login that expired two days ago (deleted).
    sqlx::query!(
        "INSERT INTO auth.login_challenges (user_id, token_hash, client, created_at, expires_at)
         VALUES ($1, decode(repeat('cc', 32), 'hex'), 'web',
                 now() - interval '2 days', now() - interval '2 days' + interval '5 minutes')",
        user_id
    )
    .execute(&db)
    .await
    .unwrap();

    let report = maintenance::run_once(&db).await.unwrap();
    assert_eq!(report.sessions, 1);
    assert_eq!(report.tokens, 1);
    assert_eq!(report.challenges, 1);

    assert_eq!(app.active_sessions(user_id).await, 1, "live session kept");
    let remaining = sqlx::query_scalar!(r#"SELECT count(*) AS "n!" FROM auth.user_tokens"#)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(remaining, 1, "valid token kept");

    let again = maintenance::run_once(&db).await.unwrap();
    assert_eq!(again, maintenance::CleanupReport::default(), "idempotent");
}

#[sqlx::test]
async fn cleanup_keeps_automation_runs_for_ninety_days(db: PgPool) {
    let app = TestApp::new(db.clone());
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let rule = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Retention",
            "trigger": { "kind": "task_created" },
            "actions": [{ "kind": "post_comment", "body": "Kept" }]
        }),
    )
    .await;
    let task = tasks::create(&admin, &board.group, "Kept").await;
    let rule_id: Uuid = rule.parse().unwrap();
    let task_id: Uuid = task.parse().unwrap();

    sqlx::query!(
        r#"INSERT INTO automations.automation_runs
               (automation_id, task_id, idempotency_key, chain_depth, outcome,
                started_at, finished_at)
           VALUES ($1, $2, 'old', 1, 'succeeded',
                   now() - interval '91 days', now() - interval '91 days' + interval '1 second')"#,
        rule_id,
        task_id,
    )
    .execute(&db)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO automations.automation_runs
               (automation_id, task_id, idempotency_key, chain_depth, outcome,
                started_at, finished_at)
           VALUES ($1, $2, 'new', 1, 'succeeded',
                   now() - interval '89 days', now() - interval '89 days' + interval '1 second')"#,
        rule_id,
        task_id,
    )
    .execute(&db)
    .await
    .unwrap();

    let report = maintenance::run_once(&db).await.unwrap();
    assert_eq!(report.automation_runs, 1);
    let remaining =
        sqlx::query_scalar!(r#"SELECT count(*) AS "n!" FROM automations.automation_runs"#)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(remaining, 1, "recent run kept");
}
