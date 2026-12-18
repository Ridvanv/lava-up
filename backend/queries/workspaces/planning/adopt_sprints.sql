-- Gives every sprint of the other spaces that has no planning task one, in the planning list
-- ($1, of team workspace $2): titled after the sprint, in the month the sprint starts, with the
-- list's first status of the matching category (planned → not started, active → active,
-- completed → completed). Numbers come from the list's counter in one go.
WITH pending AS (
    SELECT sprint.id, sprint.name, sprint.start_date, sprint.status,
           row_number() OVER (ORDER BY sprint.start_date, sprint.id) AS n
    FROM tasks.sprints sprint
    JOIN workspaces.groups grp ON grp.id = sprint.group_id
    JOIN workspaces.workspaces space ON space.id = grp.workspace_id
    WHERE NOT space.is_team AND space.archived_at IS NULL AND grp.archived_at IS NULL
      AND NOT EXISTS (SELECT 1 FROM tasks.tasks task WHERE task.planned_sprint_id = sprint.id)
), counter AS (
    INSERT INTO tasks.task_counters (group_id, last_number)
    SELECT $1, count(*) FROM pending HAVING count(*) > 0
    ON CONFLICT (group_id) DO UPDATE SET last_number = task_counters.last_number + EXCLUDED.last_number
    RETURNING last_number
), base AS (
    SELECT coalesce(max(position), 0) AS position FROM tasks.tasks
    WHERE group_id = $1 AND parent_task_id IS NULL
)
INSERT INTO tasks.tasks (group_id, workspace_id, number, title, status_id, position, created_by,
                         planned_month, planned_sprint_id)
SELECT $1, $2,
       counter.last_number - (SELECT count(*) FROM pending)::integer + pending.n::integer,
       pending.name,
       (SELECT status.id FROM workspaces.statuses status
        WHERE status.group_id = $1 AND status.archived_at IS NULL
          AND status.category = CASE pending.status
              WHEN 'planned' THEN 'not_started'::workspaces.status_category
              WHEN 'active' THEN 'active'::workspaces.status_category
              ELSE 'completed'::workspaces.status_category END
        ORDER BY status.is_default DESC, status.position LIMIT 1),
       base.position + pending.n * 1024,
       $3,
       date_trunc('month', pending.start_date)::date,
       pending.id
FROM pending, counter, base
