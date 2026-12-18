INSERT INTO workspaces.tags (workspace_id, name, color, created_by) VALUES ($1, $2, $3, $4)
RETURNING id, workspace_id, name, color, created_at, updated_at
