SELECT repo_owner, repo_name
FROM integrations.github_space_repos
WHERE workspace_id = $1
