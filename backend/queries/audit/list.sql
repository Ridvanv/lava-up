SELECT id, occurred_at, action AS "action: AuditAction", actor_id, target_user_id,
       workspace_id, group_id, host(ip_address) AS ip_address, details
FROM ops.audit_events
WHERE ($1::uuid IS NULL OR id < $1)
  AND ($2::uuid IS NULL OR actor_id = $2 OR target_user_id = $2)
  AND ($3::uuid IS NULL OR workspace_id = $3)
  AND ($6::uuid IS NULL OR group_id = $6)
  AND ($4::ops.audit_action IS NULL OR action = $4)
ORDER BY id DESC
LIMIT $5
