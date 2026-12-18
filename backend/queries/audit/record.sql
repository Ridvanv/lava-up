INSERT INTO ops.audit_events
    (action, actor_id, target_user_id, workspace_id, group_id, ip_address, details)
VALUES ($1, $2, $3, $4, $5, $6, $7)
