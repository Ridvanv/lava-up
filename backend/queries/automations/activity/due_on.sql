SELECT task.id FROM tasks.tasks task
JOIN workspaces.groups grp ON grp.id = task.group_id
JOIN workspaces.workspaces workspace ON workspace.id = task.workspace_id
WHERE task.workspace_id = $1 AND task.due_date = $2
  AND task.archived_at IS NULL
  AND grp.archived_at IS NULL AND workspace.archived_at IS NULL
