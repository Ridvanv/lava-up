UPDATE tasks.sprints SET status = 'active', started_at = now()
WHERE id = $1 AND status = 'planned'
