SELECT status.id, status.name,
       status.category AS "category: StatusCategory",
       count(*)::bigint AS "task_count!",
       coalesce(sum(task.story_points), 0)::bigint AS "points!"
FROM tasks.scope_tasks($1::text, $2, $3, $4, $5, $6, $7) scoped
JOIN tasks.tasks task ON task.id = scoped.task_id
JOIN workspaces.statuses status ON status.id = task.status_id
GROUP BY status.id, status.name, status.category, status.position
ORDER BY status.position, status.id
