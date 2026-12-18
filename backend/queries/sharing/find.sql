SELECT id, kind AS "kind: ShareKind",
       resource_type AS "resource_type: ShareResourceType",
       resource_id, token_hash, grantee_id,
       scope AS "scope: super::model::ShareScope",
       expires_at, revoked_at, created_by, created_at, last_used_at,
       details AS "details: Json<Value>"
FROM sharing.shares WHERE id = $1
