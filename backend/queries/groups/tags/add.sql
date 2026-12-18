INSERT INTO workspaces.group_tags (group_id, workspace_id, tag_id, added_by) VALUES ($1, $2, $3, $4)
ON CONFLICT (group_id, tag_id) DO NOTHING
