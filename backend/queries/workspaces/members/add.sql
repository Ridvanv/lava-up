INSERT INTO workspaces.workspace_members (workspace_id, user_id, added_by) VALUES ($1, $2, $3)
ON CONFLICT (workspace_id, user_id) DO NOTHING
