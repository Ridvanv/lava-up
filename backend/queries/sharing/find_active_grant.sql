SELECT id, kind AS "kind: ShareKind",
       resource_type AS "resource_type: ShareResourceType",
       resource_id, token_hash, grantee_id,
       scope AS "scope: super::model::ShareScope",
       expires_at, revoked_at, created_by, created_at, last_used_at,
       details AS "details: Json<Value>"
FROM sharing.shares
WHERE kind = 'grant' AND grantee_id = $1 AND resource_type = $2
  AND resource_id = $3 AND revoked_at IS NULL
  AND (expires_at IS NULL OR expires_at > now())
