-- A planning task as "Plan" needs it: a top-level, unarchived task of the planning list $2.
SELECT id, title, planned_sprint_id, description
FROM tasks.tasks
WHERE id = $1 AND group_id = $2 AND parent_task_id IS NULL AND archived_at IS NULL
