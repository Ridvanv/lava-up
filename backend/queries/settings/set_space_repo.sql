INSERT INTO integrations.github_space_repos (workspace_id, repo_owner, repo_name, updated_by)
VALUES ($1, $2, $3, $4)
ON CONFLICT (workspace_id) DO UPDATE
SET repo_owner = EXCLUDED.repo_owner, repo_name = EXCLUDED.repo_name,
    updated_by = EXCLUDED.updated_by, updated_at = now()
