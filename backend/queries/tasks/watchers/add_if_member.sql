INSERT INTO tasks.task_watchers (task_id, group_id, user_id)
SELECT $1, $2, $3
WHERE EXISTS (SELECT 1 FROM workspaces.group_members WHERE group_id = $2 AND user_id = $3)
ON CONFLICT (task_id, user_id) DO NOTHING
