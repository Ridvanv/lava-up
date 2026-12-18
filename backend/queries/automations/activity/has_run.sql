SELECT EXISTS (SELECT 1 FROM automations.automation_runs
WHERE automation_id = $1 AND idempotency_key = $2)
