-- The top-level tasks of the planning list, with the estimates and logged time of each task's
-- whole subtree (a running timer counts up to now). Logged time also counts the tasks of the
-- sprint the task stands for. `$2` (lowercased, or null for all) keeps only tasks whose title,
-- key, sprint name or sprint's project name contains it.
WITH RECURSIVE top AS (
    SELECT task.id, task.planned_month, task.position, task.planned_sprint_id
    FROM tasks.tasks task
    JOIN workspaces.groups grp ON grp.id = task.group_id
    LEFT JOIN tasks.sprints sprint ON sprint.id = task.planned_sprint_id
    LEFT JOIN workspaces.groups project ON project.id = sprint.group_id
    WHERE task.group_id = $1 AND task.parent_task_id IS NULL AND task.archived_at IS NULL
      AND ($2::text IS NULL
           OR strpos(lower(task.title), $2) > 0
           OR strpos(lower(grp.key || '-' || task.number), $2) > 0
           OR strpos(lower(sprint.name), $2) > 0
           OR strpos(lower(project.name), $2) > 0)
), tree AS (
    SELECT id AS root_id, id FROM top
    UNION ALL
    SELECT tree.root_id, child.id
    FROM tasks.tasks child JOIN tree ON child.parent_task_id = tree.id
    WHERE child.archived_at IS NULL
)
SELECT top.id AS "id!",
       top.planned_month,
       (SELECT coalesce(sum(task.time_estimate_minutes), 0)
        FROM tree JOIN tasks.tasks task ON task.id = tree.id
        WHERE tree.root_id = top.id)::bigint AS "estimate_minutes!",
       (SELECT coalesce(sum(floor(extract(EPOCH FROM (coalesce(entry.ended_at, now()) - entry.started_at)))), 0)
        FROM tree JOIN tasks.time_entries entry ON entry.task_id = tree.id
        WHERE tree.root_id = top.id)::bigint
       + (SELECT coalesce(sum(floor(extract(EPOCH FROM (coalesce(entry.ended_at, now()) - entry.started_at)))), 0)
          FROM tasks.tasks work JOIN tasks.time_entries entry ON entry.task_id = work.id
          WHERE top.planned_sprint_id IS NOT NULL AND work.sprint_id = top.planned_sprint_id
            AND work.archived_at IS NULL)::bigint AS "tracked_seconds!"
FROM top
ORDER BY top.planned_month NULLS LAST, top.position, top.id
LIMIT 5000
