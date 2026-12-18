SELECT EXISTS (SELECT 1 FROM workspaces.groups work_group WHERE work_group.id = $1 AND work_group.workspace_id = $2)
