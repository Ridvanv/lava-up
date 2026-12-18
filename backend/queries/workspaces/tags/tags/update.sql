UPDATE workspaces.tags SET name = COALESCE($2, name), color = COALESCE($3, color)
WHERE id = $1
RETURNING id, workspace_id, name, color, created_at, updated_at
