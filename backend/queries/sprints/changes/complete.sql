UPDATE tasks.sprints SET status = 'completed', completed_at = now()
WHERE id = $1 AND status = 'active'
