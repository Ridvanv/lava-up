INSERT INTO dashboards.dashboards (workspace_id, owner_id, name, visibility, group_id)
VALUES ($1, $2, $3, $4::dashboards.dashboard_visibility, $5)
RETURNING id, workspace_id, group_id, owner_id,
          visibility AS "visibility: DashboardVisibility", name,
          created_at, updated_at, archived_at
