use super::GitHubService;
use crate::error::{AppError, AppResult};

impl GitHubService {
    pub(super) async fn default_branch(
        &self,
        token: &str,
        owner: &str,
        repo: &str,
    ) -> AppResult<String> {
        let url = format!("https://api.github.com/repos/{owner}/{repo}");
        let resp = self
            .http()
            .get(url)
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|e| {
                tracing::error!("github repo lookup failed: {e}");
                AppError::ServiceUnavailable
            })?;
        if !resp.status().is_success() {
            return Err(AppError::conflict(format!(
                "GitHub repo lookup failed ({})",
                resp.status()
            )));
        }
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|_| AppError::ServiceUnavailable)?;
        body.get("default_branch")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .ok_or_else(|| AppError::conflict("GitHub repo has no default_branch"))
    }

    pub(super) async fn ref_sha(
        &self,
        token: &str,
        owner: &str,
        repo: &str,
        base: &str,
    ) -> AppResult<String> {
        let base = base.trim_start_matches("refs/heads/");
        let url = format!("https://api.github.com/repos/{owner}/{repo}/git/ref/heads/{base}");
        let resp = self
            .http()
            .get(url)
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|e| {
                tracing::error!("github ref lookup failed: {e}");
                AppError::ServiceUnavailable
            })?;
        if !resp.status().is_success() {
            return Err(AppError::conflict(format!(
                "GitHub base ref lookup failed ({})",
                resp.status()
            )));
        }
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|_| AppError::ServiceUnavailable)?;
        body.pointer("/object/sha")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .ok_or_else(|| AppError::conflict("GitHub ref missing sha"))
    }

    pub(super) async fn create_git_ref(
        &self,
        token: &str,
        owner: &str,
        repo: &str,
        branch: &str,
        sha: &str,
    ) -> AppResult<()> {
        let url = format!("https://api.github.com/repos/{owner}/{repo}/git/refs");
        let resp = self
            .http()
            .post(url)
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json")
            .json(&serde_json::json!({"ref": format!("refs/heads/{branch}"), "sha": sha}))
            .send()
            .await
            .map_err(|e| {
                tracing::error!("github create ref failed: {e}");
                AppError::ServiceUnavailable
            })?;
        if resp.status().is_success() || resp.status().as_u16() == 422 {
            return Ok(());
        }
        Err(AppError::conflict(format!(
            "GitHub branch creation failed ({})",
            resp.status()
        )))
    }
}
