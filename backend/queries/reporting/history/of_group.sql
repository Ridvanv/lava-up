SELECT sprint.id, sprint.name, sprint.end_date AS "end_date!",
       sprint.completed_at AS "completed_at!",
       (SELECT to_jsonb(done) - 'sprint_id' - 'completed_by'
        FROM tasks.sprint_completions done WHERE done.sprint_id = sprint.id)
       AS "completion!: Json<SprintCompletion>"
FROM tasks.sprints sprint
JOIN tasks.sprint_completions done ON done.sprint_id = sprint.id
WHERE sprint.group_id = $1
ORDER BY sprint.completed_at DESC, sprint.id DESC
LIMIT 20
