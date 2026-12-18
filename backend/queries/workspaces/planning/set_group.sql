UPDATE workspaces.workspaces SET planning_group_id = $2 WHERE id = $1 AND planning_group_id IS NULL
