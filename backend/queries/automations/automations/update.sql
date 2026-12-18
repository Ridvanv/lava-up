UPDATE automations.automations SET
    name = COALESCE($2, name),
    enabled = COALESCE($3, enabled),
    trigger = $4, conditions = $5, actions = $6,
    version = version + 1
WHERE id = $1
RETURNING id, group_id, name, enabled,
          trigger AS "trigger: Json<Trigger>",
          conditions AS "conditions: Json<Vec<Condition>>",
          actions AS "actions: Json<Vec<Action>>",
          checkpoint, version, created_by, created_at, updated_at
