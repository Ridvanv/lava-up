SELECT archived_at IS NOT NULL AS "archived!" FROM tasks.epics
WHERE id = $1 AND group_id = $2
