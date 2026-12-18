UPDATE automations.automations SET checkpoint = $2
WHERE id = $1 AND (
    checkpoint IS NULL
    OR (SELECT occurred_at FROM tasks.task_activity WHERE id = checkpoint)
       < (SELECT occurred_at FROM tasks.task_activity WHERE id = $2)
)
