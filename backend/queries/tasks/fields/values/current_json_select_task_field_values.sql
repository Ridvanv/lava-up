SELECT kind::text AS "kind!", text_value, number_value, date_value, bool_value,
       option_id, user_id
FROM tasks.task_field_values WHERE task_id = $1 AND field_id = $2
