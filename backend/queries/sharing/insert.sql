INSERT INTO sharing.shares
   (kind, resource_type, resource_id, token_hash, grantee_id,
    expires_at, created_by, details)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
RETURNING id, kind AS "kind: ShareKind",
          resource_type AS "resource_type: ShareResourceType",
          resource_id, token_hash, grantee_id,
          scope AS "scope: super::model::ShareScope",
          expires_at, revoked_at, created_by, created_at, last_used_at,
          details AS "details: Json<Value>"
