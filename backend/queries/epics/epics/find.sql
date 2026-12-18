SELECT epic.id, epic.group_id, epic.name, epic.description, epic.color,
       epic.start_date, epic.target_date, epic.created_by, epic.created_at,
       epic.updated_at, epic.archived_at,
       tasks.plan_progress(NULL, epic.id) AS "progress!: Json<Progress>"
FROM tasks.epics epic
WHERE epic.id = $1
