-- A caller's runs, newest first. A run still "running" after 15 minutes was cut off by a restart.
SELECT run.id, run.workspace_id, run.group_id, work_group.name AS list_name, run.name, run.scope,
       run.provider, run.model, run.task_count,
       CASE WHEN run.status = 'running' AND run.created_at < now() - interval '15 minutes'
            THEN 'failed' ELSE run.status END AS "status!",
       CASE WHEN run.status = 'running' AND run.created_at < now() - interval '15 minutes'
            THEN 'Interrupted. Generate it again.' ELSE run.error END AS error,
       run.doc_id, run.announced, run.created_at, run.finished_at
FROM integrations.ai_runs run
JOIN workspaces.groups work_group ON work_group.id = run.group_id
WHERE run.requested_by = $1 AND ($2::uuid IS NULL OR run.id = $2)
ORDER BY run.id DESC
LIMIT $3
