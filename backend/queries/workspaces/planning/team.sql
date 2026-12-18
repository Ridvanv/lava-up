SELECT id, name, planning_group_id FROM workspaces.workspaces
WHERE is_team AND archived_at IS NULL
