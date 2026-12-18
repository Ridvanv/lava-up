use uuid::Uuid;

use super::super::{model::GitHubRefType, repository};
use super::{
    GitHubService,
    webhook_parse::{extract_task_keys, verify_signature},
};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    tasks::{self, model::NewActivity},
};

pub(super) async fn handle_webhook(
    svc: &GitHubService,
    delivery_id: &str,
    event: &str,
    signature: Option<&str>,
    body: &[u8],
) -> AppResult<()> {
    let config = svc.config().await?;
    let Some(secret) = config.webhook_secret.as_deref() else {
        return Err(AppError::Forbidden);
    };
    // Verify before anything is stored: unsigned requests must not write rows
    // or claim a delivery id ahead of the genuine delivery.
    if !verify_signature(secret, body, signature.unwrap_or("")) {
        return Err(AppError::Forbidden);
    }
    let payload: serde_json::Value = serde_json::from_slice(body)
        .map_err(|_| AppError::BadRequest("invalid webhook payload".into()))?;
    let inserted = repository::insert_webhook_delivery(
        &svc.db,
        Uuid::now_v7(),
        delivery_id,
        event,
        true,
        &payload,
    )
    .await?;
    if !inserted {
        return Ok(());
    }
    let result = process_webhook_event(svc, event, &payload).await;
    let failure = result.as_ref().err().map(ToString::to_string);
    repository::mark_webhook_processed(&svc.db, delivery_id, failure.as_deref()).await?;
    result
}

async fn process_webhook_event(
    svc: &GitHubService,
    event: &str,
    payload: &serde_json::Value,
) -> AppResult<()> {
    match event {
        "push" => process_push(svc, payload).await,
        "pull_request" => process_pull_request(svc, payload).await,
        _ => Ok(()),
    }
}

async fn process_push(svc: &GitHubService, payload: &serde_json::Value) -> AppResult<()> {
    let repo_owner = payload
        .pointer("/repository/owner/login")
        .or_else(|| payload.pointer("/repository/owner/name"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let repo_name = payload
        .pointer("/repository/name")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if repo_owner.is_empty() || repo_name.is_empty() {
        return Ok(());
    }
    let repo_full = format!("{repo_owner}/{repo_name}");
    let commits = payload
        .get("commits")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    for commit in commits {
        let msg = commit.get("message").and_then(|v| v.as_str()).unwrap_or("");
        let url = commit
            .get("url")
            .and_then(|v| v.as_str())
            .map(str::to_owned);
        let sha = commit
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let short = &sha[..sha.len().min(40)];
        for key in extract_task_keys(msg) {
            if let Some((task_id, workspace_id)) = task_by_key(svc, &key).await? {
                let mut tx = svc.db.begin().await?;
                let link = repository::insert_link(
                    &mut *tx,
                    Uuid::now_v7(),
                    task_id,
                    workspace_id,
                    repo_owner,
                    repo_name,
                    GitHubRefType::Commit,
                    short,
                    url.as_deref(),
                    Some(&sha),
                    None,
                )
                .await?;
                tasks::repository::activity::record(&mut *tx, task_id, None, &NewActivity::new(tasks::model::ActivityKind::GitHubCommitLinked, serde_json::json!({"repo":repo_full,"sha":sha,"url":url,"message":msg.chars().take(200).collect::<String>()}))).await?;
                audit::repository::record(&mut *tx, &NewAuditEvent::for_workspace(AuditContext::system(), AuditAction::GitHubWebhookReceived, workspace_id).with_details(serde_json::json!({"event":"push","task_id":task_id,"link_id":link.id,"repo":repo_full}))).await?;
                tx.commit().await?;
            }
        }
    }
    Ok(())
}

async fn process_pull_request(svc: &GitHubService, payload: &serde_json::Value) -> AppResult<()> {
    let action = payload.get("action").and_then(|v| v.as_str()).unwrap_or("");
    if !matches!(
        action,
        "opened" | "reopened" | "closed" | "edited" | "ready_for_review" | "synchronize"
    ) {
        return Ok(());
    }
    let repo_owner = payload
        .pointer("/repository/owner/login")
        .or_else(|| payload.pointer("/repository/owner/name"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let repo_name = payload
        .pointer("/repository/name")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let pr = payload.get("pull_request").cloned().unwrap_or_default();
    let number = pr.get("number").and_then(|v| v.as_i64()).unwrap_or(0);
    let title = pr.get("title").and_then(|v| v.as_str()).unwrap_or("");
    let body = pr.get("body").and_then(|v| v.as_str()).unwrap_or("");
    let url = pr
        .get("html_url")
        .and_then(|v| v.as_str())
        .map(str::to_owned);
    if repo_owner.is_empty() || repo_name.is_empty() || number <= 0 {
        return Ok(());
    }
    let repo_full = format!("{repo_owner}/{repo_name}");
    let ref_name = format!("#{number}");
    let text = format!("{title}\n{body}");
    for key in extract_task_keys(&text) {
        if let Some((task_id, workspace_id)) = task_by_key(svc, &key).await? {
            let mut tx = svc.db.begin().await?;
            let link = repository::insert_link(
                &mut *tx,
                Uuid::now_v7(),
                task_id,
                workspace_id,
                repo_owner,
                repo_name,
                GitHubRefType::PullRequest,
                &ref_name,
                url.as_deref(),
                Some(&number.to_string()),
                None,
            )
            .await?;
            tasks::repository::activity::record(&mut *tx, task_id, None, &NewActivity::new(tasks::model::ActivityKind::GitHubPrLinked, serde_json::json!({"repo":repo_full,"number":number,"url":url,"title":title,"action":action}))).await?;
            audit::repository::record(&mut *tx, &NewAuditEvent::for_workspace(AuditContext::system(), AuditAction::GitHubWebhookReceived, workspace_id).with_details(serde_json::json!({"event":"pull_request","action":action,"task_id":task_id,"link_id":link.id,"repo":repo_full,"number":number}))).await?;
            tx.commit().await?;
        }
    }
    Ok(())
}

async fn task_by_key(svc: &GitHubService, key: &str) -> AppResult<Option<(Uuid, Uuid)>> {
    let Some((group_key, number_str)) = key.rsplit_once('-') else {
        return Ok(None);
    };
    let Ok(number) = number_str.parse::<i32>() else {
        return Ok(None);
    };
    let row = sqlx::query_file!(
        "queries/integrations/github/service/webhook/task_by_key.sql",
        group_key,
        number
    )
    .fetch_optional(&svc.db)
    .await?;
    Ok(row.map(|r| (r.id, r.workspace_id)))
}
