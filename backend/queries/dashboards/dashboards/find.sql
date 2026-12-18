SELECT id, workspace_id, group_id, owner_id,
       visibility AS "visibility: DashboardVisibility", name,
       created_at, updated_at, archived_at
FROM dashboards.dashboards WHERE id = $1
