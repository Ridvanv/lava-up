UPDATE dashboards.dashboards SET name = $2, visibility = $3::dashboards.dashboard_visibility, group_id = $4
WHERE id = $1
RETURNING id, workspace_id, group_id, owner_id,
          visibility AS "visibility: DashboardVisibility", name,
          created_at, updated_at, archived_at
