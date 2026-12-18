UPDATE dashboards.dashboards SET archived_at = clock_timestamp() WHERE id = $1
