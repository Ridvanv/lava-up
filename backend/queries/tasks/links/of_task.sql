SELECT link.id, link.kind AS "kind: LinkKind",
       link.source_task_id = $1 AS "is_source!",
       other.id AS other_task_id,
       work_group.key || '-' || other.number AS "other_key!",
       other.title AS other_title, other.group_id AS other_group_id,
       jsonb_build_object('id', status.id, 'name', status.name, 'color', status.color,
                          'category', status.category) AS "other_status!: Json<StatusLabel>",
       other.archived_at AS other_archived_at, link.created_at
FROM tasks.task_links link
JOIN tasks.tasks other ON other.id = CASE WHEN link.source_task_id = $1
                                    THEN link.target_task_id
                                    ELSE link.source_task_id END
JOIN workspaces.groups work_group ON work_group.id = other.group_id
JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
JOIN workspaces.statuses status ON status.id = other.status_id
WHERE (link.source_task_id = $1 OR link.target_task_id = $1)
  AND ($3 OR (workspace.archived_at IS NULL AND work_group.archived_at IS NULL
       AND EXISTS (SELECT 1 FROM workspaces.group_members member
                   WHERE member.group_id = other.group_id AND member.user_id = $2)))
ORDER BY link.id
