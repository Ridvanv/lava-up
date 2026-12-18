SELECT lock.locked_by, locker.display_name AS locked_by_name, lock.hidden_from
FROM tasks.backlog_point_locks lock
JOIN auth.users locker ON locker.id = lock.locked_by
WHERE lock.workspace_id = $1
