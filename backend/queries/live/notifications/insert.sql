INSERT INTO notifications.notifications
   (user_id, workspace_id, kind, resource_type, resource_id, actor_id, title, body)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
RETURNING id, user_id, workspace_id, kind AS "kind: NotificationKind",
          resource_type, resource_id, actor_id, title, body, created_at, read_at
