UPDATE integrations.ai_runs
SET status = 'succeeded', doc_id = $2, announced = $3, finished_at = now()
WHERE id = $1 AND status = 'running'
