WITH RECURSIVE moving AS (
    SELECT id FROM tasks.tasks WHERE id = ANY($2)
    UNION ALL
    SELECT child.id FROM tasks.tasks child JOIN moving ON child.parent_task_id = moving.id
),
counted AS (
    SELECT task.story_points, status.category,
           task.id IN (SELECT id FROM moving) AS moves
    FROM tasks.tasks task JOIN workspaces.statuses status ON status.id = task.status_id
    WHERE task.sprint_id = $1 AND task.archived_at IS NULL
)
INSERT INTO tasks.sprint_completions (
    sprint_id, total_tasks, completed_tasks, cancelled_tasks, total_points,
    completed_points, moved_tasks, moved_points, moved_to_sprint_id, completed_by)
SELECT $1, count(*),
       count(*) FILTER (WHERE category = 'completed' AND NOT moves),
       count(*) FILTER (WHERE category = 'cancelled' AND NOT moves),
       coalesce(sum(story_points), 0),
       coalesce(sum(story_points) FILTER (WHERE category = 'completed' AND NOT moves), 0),
       count(*) FILTER (WHERE moves),
       coalesce(sum(story_points) FILTER (WHERE moves), 0),
       $3, $4
FROM counted
