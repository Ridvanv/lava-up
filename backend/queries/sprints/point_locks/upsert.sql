INSERT INTO tasks.sprint_point_locks (sprint_id, locked_by, hidden_from)
VALUES ($1, $2, $3)
ON CONFLICT (sprint_id) DO UPDATE
SET hidden_from = EXCLUDED.hidden_from,
    updated_at = now()
WHERE tasks.sprint_point_locks.locked_by = EXCLUDED.locked_by
