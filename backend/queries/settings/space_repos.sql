SELECT repo.workspace_id, workspace.name AS workspace_name, repo.repo_owner, repo.repo_name
FROM integrations.github_space_repos repo
JOIN workspaces.workspaces workspace ON workspace.id = repo.workspace_id
WHERE workspace.archived_at IS NULL
ORDER BY workspace.name, workspace.id
