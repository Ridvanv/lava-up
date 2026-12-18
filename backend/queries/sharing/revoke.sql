UPDATE sharing.shares SET revoked_at = now()
WHERE id = $1 AND revoked_at IS NULL
RETURNING id, kind AS "kind: ShareKind",
          resource_type AS "resource_type: ShareResourceType",
          resource_id, token_hash, grantee_id,
          scope AS "scope: super::model::ShareScope",
          expires_at, revoked_at, created_by, created_at, last_used_at,
          details AS "details: Json<Value>"
