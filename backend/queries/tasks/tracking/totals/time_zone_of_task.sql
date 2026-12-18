SELECT workspace.time_zone FROM tasks.tasks task
JOIN workspaces.workspaces workspace ON workspace.id = task.workspace_id
WHERE task.id = $1
