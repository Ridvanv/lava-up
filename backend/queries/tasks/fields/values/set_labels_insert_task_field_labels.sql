INSERT INTO tasks.task_field_labels (task_id, group_id, field_id, option_id)
SELECT $1, $2, $3, option_id FROM unnest($4::uuid[]) AS option_id
