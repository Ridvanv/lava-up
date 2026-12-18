SELECT id, user_id, workspace_id, kind AS "kind: NotificationKind",
       resource_type, resource_id, actor_id, title, body, created_at, read_at
FROM notifications.notifications
WHERE user_id = $1 AND ($2::uuid IS NULL OR id < $2)
ORDER BY id DESC
LIMIT $3
