SELECT id, task_id, workspace_id, repo_owner, repo_name, ref_type, ref_name,
       ref_url, external_id, created_by, created_at
FROM integrations.task_github_links WHERE id = $1
