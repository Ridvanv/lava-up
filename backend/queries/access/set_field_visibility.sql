UPDATE tasks.custom_fields SET visibility = $2
WHERE id = $1 AND archived_at IS NULL
