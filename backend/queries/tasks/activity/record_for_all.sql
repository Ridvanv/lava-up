INSERT INTO tasks.task_activity
    (task_id, kind, actor_id, automation_id, chain_depth, details)
SELECT task_id, $2, $3, $4, $5, $6 FROM unnest($1::uuid[]) AS task_id
