DELETE FROM automations.automation_runs WHERE id IN (
SELECT id FROM automations.automation_runs WHERE finished_at < $1 LIMIT $2)
