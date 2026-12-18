WITH map AS (SELECT * FROM unnest($1::uuid[], $2::uuid[]) AS m(old_id, new_id))
INSERT INTO tasks.task_field_values (task_id, group_id, field_id, kind, text_value, number_value,
                               date_value, bool_value, option_id, user_id, sort_key,
                               match_key, updated_by)
SELECT map.new_id, $3, value.field_id, value.kind, value.text_value, value.number_value,
       value.date_value, value.bool_value, value.option_id, value.user_id, value.sort_key,
       value.match_key, value.updated_by
FROM tasks.task_field_values value JOIN map ON map.old_id = value.task_id
WHERE value.user_id IS NULL
   OR EXISTS (SELECT 1 FROM workspaces.group_members member
              WHERE member.group_id = $3 AND member.user_id = value.user_id)
