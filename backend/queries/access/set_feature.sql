INSERT INTO workspaces.workspace_feature_gates (workspace_id, feature, enabled)
VALUES ($1, $2, $3)
ON CONFLICT (workspace_id, feature) DO UPDATE SET enabled = EXCLUDED.enabled
