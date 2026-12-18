-- A run still marked running after six hours was interrupted (crash or restart).
UPDATE ops.backup_runs
SET status = 'failed', finished_at = now(), error = 'interrupted'
WHERE kind = $1 AND status = 'running' AND started_at < now() - interval '6 hours'
