SELECT EXISTS (
    SELECT 1 FROM tasks.tasks task JOIN tasks.sprints sprint ON sprint.id = task.sprint_id
    WHERE task.id = $1 AND sprint.status = 'completed'
) AS "completed!"
