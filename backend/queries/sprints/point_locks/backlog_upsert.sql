INSERT INTO tasks.backlog_point_locks (workspace_id, locked_by, hidden_from)
VALUES ($1, $2, $3)
ON CONFLICT (workspace_id) DO UPDATE
SET hidden_from = EXCLUDED.hidden_from,
    updated_at = now()
WHERE tasks.backlog_point_locks.locked_by = EXCLUDED.locked_by
