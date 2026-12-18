SELECT EXISTS (
SELECT 1 FROM workspaces.statuses status
JOIN workspaces.groups work_group ON work_group.id = status.group_id
WHERE status.id = $1 AND work_group.workspace_id = $2)
