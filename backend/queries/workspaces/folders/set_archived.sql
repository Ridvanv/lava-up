UPDATE workspaces.workspace_folders SET archived_at = CASE WHEN $2 THEN now() ELSE NULL END WHERE id = $1
