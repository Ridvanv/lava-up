SELECT id, task_id, workspace_id, repo_owner, repo_name, ref_type, ref_name,
       ref_url, external_id, created_by, created_at
FROM integrations.task_github_links WHERE task_id = $1 ORDER BY created_at, id
