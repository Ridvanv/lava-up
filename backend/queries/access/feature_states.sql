SELECT feature AS "feature!: Feature",
       workspaces.workspace_feature_enabled($1, feature) AS "enabled!"
FROM unnest(enum_range(NULL::workspaces.workspace_feature)) AS feature
ORDER BY feature
