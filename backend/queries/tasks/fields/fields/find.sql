SELECT id, group_id, name, kind AS "kind: FieldKind",
       visibility AS "visibility: crate::access::model::FieldVisibility",
       position, created_at, updated_at, archived_at
FROM tasks.custom_fields WHERE id = $1
