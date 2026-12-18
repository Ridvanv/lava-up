UPDATE tasks.tasks
SET title = COALESCE($2, title),
    description = CASE WHEN $3 THEN $4 ELSE description END,
    status_id = COALESCE($5, status_id),
    kind = COALESCE($6, kind),
    priority = CASE WHEN $7 THEN $8 ELSE priority END,
    start_date = CASE WHEN $9 THEN $10 ELSE start_date END,
    due_date = CASE WHEN $11 THEN $12 ELSE due_date END,
    story_points = CASE WHEN $13 THEN $14 ELSE story_points END
WHERE id = $1
