SELECT id FROM workspaces.statuses WHERE group_id = $1 AND archived_at IS NULL
