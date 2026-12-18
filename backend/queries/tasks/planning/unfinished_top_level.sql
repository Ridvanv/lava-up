SELECT task.id FROM tasks.tasks task
JOIN workspaces.statuses status ON status.id = task.status_id
WHERE task.sprint_id = $1
  AND task.parent_task_id IS NULL
  AND task.archived_at IS NULL
  AND status.category IN ('not_started', 'active')
ORDER BY task.id
