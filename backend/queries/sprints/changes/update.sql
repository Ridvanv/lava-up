UPDATE tasks.sprints
SET name = COALESCE($2, name),
    goal = CASE WHEN $3 THEN $4 ELSE goal END,
    start_date = COALESCE($5, start_date),
    end_date = COALESCE($6, end_date),
    lead_id = COALESCE($7, lead_id)
WHERE id = $1
