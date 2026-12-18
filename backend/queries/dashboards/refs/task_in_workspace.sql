SELECT EXISTS (SELECT 1 FROM tasks.tasks task WHERE task.id = $1 AND task.workspace_id = $2)
