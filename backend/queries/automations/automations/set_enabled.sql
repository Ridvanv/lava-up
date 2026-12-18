UPDATE automations.automations SET enabled = $2 WHERE id = $1
RETURNING id, group_id, name, enabled,
          trigger AS "trigger: Json<Trigger>",
          conditions AS "conditions: Json<Vec<Condition>>",
          actions AS "actions: Json<Vec<Action>>",
          checkpoint, version, created_by, created_at, updated_at
