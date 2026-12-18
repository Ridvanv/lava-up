-- Links a prep task to the sprint "Plan" created for it, moving it to the sprint's start month.
-- No row when the task already has a sprint.
UPDATE tasks.tasks
SET planned_sprint_id = $2, planned_month = date_trunc('month', $3::date)::date, updated_at = now()
WHERE id = $1 AND planned_sprint_id IS NULL
