INSERT INTO workspaces.workspace_members (workspace_id, user_id, weekly_capacity_minutes, work_days)
VALUES ($1, $2, $3, $4)
ON CONFLICT (workspace_id, user_id)
DO UPDATE SET weekly_capacity_minutes = $3, work_days = $4
