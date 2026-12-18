SELECT id, kind, status, started_at, finished_at, object_name, bytes, error, details
FROM ops.backup_runs ORDER BY started_at DESC, id DESC LIMIT $1
