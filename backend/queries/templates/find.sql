SELECT id,workspace_id,kind as "kind: TemplateKind",name,description,payload,created_by,created_at,updated_at,archived_at FROM workspaces.templates WHERE id=$1
