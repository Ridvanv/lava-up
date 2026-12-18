INSERT INTO tasks.task_field_values
    (task_id, group_id, field_id, kind, text_value, number_value, date_value, bool_value,
     option_id, user_id, sort_key, match_key, updated_by)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
ON CONFLICT (task_id, field_id) DO UPDATE
SET text_value = EXCLUDED.text_value, number_value = EXCLUDED.number_value,
    date_value = EXCLUDED.date_value, bool_value = EXCLUDED.bool_value,
    option_id = EXCLUDED.option_id, user_id = EXCLUDED.user_id,
    sort_key = EXCLUDED.sort_key, match_key = EXCLUDED.match_key,
    updated_by = EXCLUDED.updated_by, updated_at = now()
