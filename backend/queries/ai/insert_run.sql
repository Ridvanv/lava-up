INSERT INTO integrations.ai_runs
    (id, kind, requested_by, workspace_id, group_id, name, scope, provider, model, task_count)
VALUES ($1, 'delivery_document', $2, $3, $4, $5, $6, $7, $8, $9)
