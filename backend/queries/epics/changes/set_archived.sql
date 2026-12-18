UPDATE tasks.epics SET archived_at = CASE WHEN $2 THEN now() ELSE NULL END WHERE id = $1
