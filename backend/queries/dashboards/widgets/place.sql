UPDATE dashboards.dashboard_widgets
SET x = $2, y = $3, width = $4, height = $5
WHERE id = $1 AND dashboard_id = $6
