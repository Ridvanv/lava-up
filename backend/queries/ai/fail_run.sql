UPDATE integrations.ai_runs
SET status = 'failed', error = left($2, 500), finished_at = now()
WHERE id = $1 AND status = 'running'
