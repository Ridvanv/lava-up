SELECT EXISTS (
SELECT 1 FROM tasks.sprints sprint
JOIN workspaces.groups work_group ON work_group.id = sprint.group_id
WHERE sprint.id = $1 AND work_group.workspace_id = $2)
