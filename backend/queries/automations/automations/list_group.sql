SELECT id, group_id, name, enabled,
       trigger AS "trigger: Json<Trigger>",
       conditions AS "conditions: Json<Vec<Condition>>",
       actions AS "actions: Json<Vec<Action>>",
       checkpoint, version, created_by, created_at, updated_at
FROM automations.automations WHERE group_id = $1 ORDER BY id
