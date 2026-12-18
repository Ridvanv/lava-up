SELECT ranked.id AS "id!", ranked.status_id AS "status_id!",
       ranked.column_tasks AS "column_tasks!", ranked.column_points AS "column_points!"
FROM (
    SELECT task.id, task.status_id,
           row_number() OVER (PARTITION BY task.status_id
                              ORDER BY task.position, task.id) AS rank,
           count(*) OVER (PARTITION BY task.status_id) AS column_tasks,
           coalesce(sum(task.story_points) OVER (PARTITION BY task.status_id), 0)
               AS column_points
    FROM tasks.tasks task
    WHERE (task.group_id = $1 OR EXISTS (
             SELECT 1 FROM tasks.task_group_links link
             WHERE link.task_id = task.id AND link.group_id = $1))
      AND task.archived_at IS NULL
      AND ($2 OR task.parent_task_id IS NULL)
      AND ($3::uuid IS NULL OR task.sprint_id = $3)
      AND (NOT $4 OR task.sprint_id IS NULL)
      AND ($5::uuid IS NULL OR task.epic_id = $5)
      AND ($6::uuid IS NULL OR EXISTS (SELECT 1 FROM tasks.task_assignees assignee
           WHERE assignee.task_id = task.id AND assignee.user_id = $6))
      AND ($7::uuid IS NULL OR EXISTS (SELECT 1 FROM tasks.task_tags applied
           WHERE applied.task_id = task.id AND applied.tag_id = $7))
      AND ($8::tasks.task_kind IS NULL OR task.kind = $8)
) ranked
WHERE ranked.rank <= $9
ORDER BY ranked.status_id, ranked.rank
