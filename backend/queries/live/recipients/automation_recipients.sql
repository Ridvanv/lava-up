SELECT id AS "id!" FROM (
    SELECT requested.id
    FROM unnest($3::uuid[]) AS requested(id)
    JOIN auth.users account ON account.id = requested.id
    WHERE account.status <> 'deactivated'
      AND EXISTS (SELECT 1 FROM workspaces.group_members member
                  WHERE member.group_id = $2 AND member.user_id = requested.id)
    UNION
    SELECT watcher.user_id FROM tasks.task_watchers watcher
    WHERE watcher.task_id = $1 AND $4
) AS recipients ORDER BY id
