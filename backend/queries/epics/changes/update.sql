UPDATE tasks.epics
SET name = COALESCE($2, name),
    description = CASE WHEN $3 THEN $4 ELSE description END,
    color = COALESCE($5, color),
    start_date = CASE WHEN $6 THEN $7 ELSE start_date END,
    target_date = CASE WHEN $8 THEN $9 ELSE target_date END
WHERE id = $1
