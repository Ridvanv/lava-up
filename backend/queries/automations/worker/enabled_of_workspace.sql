SELECT automation.id, automation.group_id, automation.name, automation.enabled,
       automation.trigger AS "trigger: Json<Trigger>",
       automation.conditions AS "conditions: Json<Vec<Condition>>",
       automation.actions AS "actions: Json<Vec<Action>>",
       automation.checkpoint, automation.version, automation.created_by,
       automation.created_at, automation.updated_at
FROM automations.automations automation
JOIN workspaces.groups grp ON grp.id = automation.group_id
WHERE grp.workspace_id = $1 AND automation.enabled
ORDER BY automation.id
