SELECT task.id FROM tasks.tasks task
JOIN workspaces.groups work_group ON work_group.id = task.group_id
WHERE work_group.workspace_id = $1 AND work_group.key = $2 AND task.number = $3
