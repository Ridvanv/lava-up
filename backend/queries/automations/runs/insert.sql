INSERT INTO automations.automation_runs
    (automation_id, task_id, source_activity_id, idempotency_key,
     chain_depth, outcome, error)
VALUES ($1, $2, $3, $4, $5, $6, $7)
ON CONFLICT (automation_id, idempotency_key) DO NOTHING
RETURNING id, automation_id, task_id, source_activity_id, chain_depth,
          outcome AS "outcome: RunOutcome", error, started_at, finished_at
