SELECT count(*) AS "count!" FROM tasks.task_links
WHERE source_task_id = $1 OR target_task_id = $1
