SELECT epic.id, epic.group_id, epic.name, epic.description, epic.color,
       epic.start_date, epic.target_date, epic.created_by, epic.created_at,
       epic.updated_at, epic.archived_at,
       tasks.plan_progress(NULL, epic.id) AS "progress!: Json<Progress>"
FROM tasks.epics epic
WHERE epic.group_id = $1
  AND (epic.archived_at IS NOT NULL) = $2
  AND ($3::uuid IS NULL OR epic.id > $3)
ORDER BY epic.id
LIMIT $4
