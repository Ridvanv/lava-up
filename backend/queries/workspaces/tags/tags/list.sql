SELECT id, workspace_id, name, color, created_at, updated_at
FROM workspaces.tags WHERE workspace_id = $1
ORDER BY lower(name), id
