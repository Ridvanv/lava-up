SELECT count(*) AS "count!" FROM automations.automation_runs
WHERE automation_id = $1 AND task_id = $2 AND outcome = 'succeeded'
