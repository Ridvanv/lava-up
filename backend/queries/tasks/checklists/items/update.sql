UPDATE tasks.task_checklist_items
SET text = COALESCE($2, text),
    done = COALESCE($3, done),
    done_at = CASE WHEN $3 IS NULL THEN done_at WHEN $3 THEN now() ELSE NULL END,
    done_by = CASE WHEN $3 IS NULL THEN done_by WHEN $3 THEN $4 ELSE NULL END,
    assignee_id = CASE WHEN $5 THEN $6 ELSE assignee_id END
WHERE id = $1
