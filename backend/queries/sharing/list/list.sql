SELECT share.id, share.kind AS "kind: ShareKind",
       share.resource_type AS "resource_type: ShareResourceType",
       share.resource_id, share.token_hash, share.grantee_id,
       share.scope AS "scope: ShareScope",
       share.expires_at, share.revoked_at, share.created_by,
       share.created_at, share.last_used_at,
       share.details AS "details: Json<Value>",
       grantee.email AS "grantee_email?"
FROM sharing.shares share
LEFT JOIN auth.users grantee ON grantee.id = share.grantee_id
WHERE share.resource_type = $1 AND share.resource_id = $2
ORDER BY share.created_at DESC, share.id DESC
