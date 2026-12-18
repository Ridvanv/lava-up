SELECT EXISTS (
SELECT 1 FROM tasks.epics epic
JOIN workspaces.groups work_group ON work_group.id = epic.group_id
WHERE epic.id = $1 AND work_group.workspace_id = $2)
