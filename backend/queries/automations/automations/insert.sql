INSERT INTO automations.automations
    (group_id, name, enabled, trigger, conditions, actions, created_by, checkpoint)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
RETURNING id, group_id, name, enabled,
          trigger AS "trigger: Json<Trigger>",
          conditions AS "conditions: Json<Vec<Condition>>",
          actions AS "actions: Json<Vec<Action>>",
          checkpoint, version, created_by, created_at, updated_at
