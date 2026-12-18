UPDATE tasks.task_field_values stored SET sort_key = choice.position
FROM tasks.custom_field_options choice
WHERE stored.field_id = $1 AND choice.id = stored.option_id
