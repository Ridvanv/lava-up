SELECT task.id AS "id!", task.group_id AS "group_id!",
       task.parent_task_id IS NOT NULL AS "is_subtask!",
       task.archived_at IS NOT NULL AS "is_archived!",
       task.sprint_id,
       coalesce(sprint.status = 'completed', false) AS "in_completed_sprint!"
FROM tasks.tasks task
LEFT JOIN tasks.sprints sprint ON sprint.id = task.sprint_id
WHERE task.id = ANY($1)
