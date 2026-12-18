INSERT INTO workspaces.workspace_tags (workspace_id, tag_id, added_by) VALUES ($1, $2, $3)
ON CONFLICT (workspace_id, tag_id) DO NOTHING
