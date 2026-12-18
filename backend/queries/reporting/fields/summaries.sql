WITH scoped AS (
    SELECT task_id, group_id FROM tasks.scope_tasks($1::text, $2, $3, $4, $5, $6, $7)
    WHERE is_leaf
),
number_agg AS (
    SELECT field.id AS field_id, field.name, field.group_id, field.position,
           count(stored.task_id) AS value_count,
           coalesce(sum(stored.number_value), 0)::double precision AS total,
           coalesce(avg(stored.number_value), 0)::double precision AS average
    FROM tasks.custom_fields field
    JOIN scoped ON scoped.group_id = field.group_id
    LEFT JOIN tasks.task_field_values stored ON stored.task_id = scoped.task_id
        AND stored.field_id = field.id AND stored.kind = 'number'
    WHERE field.kind = 'number' AND field.archived_at IS NULL
       AND ($8 OR field.visibility <> 'manager'::tasks.field_visibility)
    GROUP BY field.id, field.name, field.group_id, field.position
),
dropdown_agg AS (
    SELECT field.id AS field_id, field.name AS field_name,
           field.group_id, field.position,
           option.id AS option_id, option.name AS option_name,
           option.position AS option_position,
           count(stored.task_id) AS option_count
    FROM tasks.custom_fields field
    JOIN scoped ON scoped.group_id = field.group_id
    JOIN tasks.custom_field_options option ON option.field_id = field.id
    LEFT JOIN tasks.task_field_values stored ON stored.task_id = scoped.task_id
        AND stored.field_id = field.id AND stored.option_id = option.id
    WHERE field.kind = 'dropdown' AND field.archived_at IS NULL
       AND ($8 OR field.visibility <> 'manager'::tasks.field_visibility)
    GROUP BY field.id, field.name, field.group_id, field.position,
             option.id, option.name, option.position
),
numbers AS (
    SELECT jsonb_agg(jsonb_build_object(
               'field_id', field_id, 'name', name,
               'value_count', value_count, 'sum', total, 'average', average)
           ORDER BY group_id, position, field_id) AS rows
    FROM number_agg
),
dropdowns AS (
    SELECT jsonb_agg(jsonb_build_object(
               'field_id', field_id, 'field_name', field_name,
               'option_id', option_id, 'option_name', option_name,
               'count', option_count)
           ORDER BY group_id, position, field_id, option_position, option_id) AS rows
    FROM dropdown_agg
)
SELECT jsonb_build_object(
           'numbers', coalesce((SELECT rows FROM numbers), '[]'::jsonb),
           'dropdowns', coalesce((SELECT rows FROM dropdowns), '[]'::jsonb))
       AS "fields!: Json<FieldSummaries>"
