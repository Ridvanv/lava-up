SELECT id, automation_id, task_id, source_activity_id, chain_depth,
       outcome AS "outcome: RunOutcome", error, started_at, finished_at
FROM automations.automation_runs
WHERE automation_id = $1 AND ($2::uuid IS NULL OR id < $2)
ORDER BY id DESC LIMIT $3
