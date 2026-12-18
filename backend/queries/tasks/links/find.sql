SELECT id, kind AS "kind: LinkKind", source_task_id, target_task_id, created_at
FROM tasks.task_links WHERE id = $1
