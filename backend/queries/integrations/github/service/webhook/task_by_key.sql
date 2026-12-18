SELECT t.id, t.workspace_id FROM tasks.tasks t JOIN workspaces.groups g ON g.id = t.group_id WHERE g.key = $1 AND t.number = $2 LIMIT 1
