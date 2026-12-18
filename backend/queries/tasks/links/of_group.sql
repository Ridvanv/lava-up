SELECT link.id, link.kind AS "kind: LinkKind", link.source_task_id,
       link.target_task_id, link.created_at
FROM tasks.task_links link
JOIN tasks.tasks source ON source.id = link.source_task_id
JOIN tasks.tasks target ON target.id = link.target_task_id
WHERE (source.group_id = $1 OR target.group_id = $1)
  AND ($2::tasks.task_link_kind IS NULL OR link.kind = $2)
  AND ($4 OR NOT EXISTS (
       SELECT 1 FROM workspaces.groups work_group
       JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
       WHERE work_group.id IN (source.group_id, target.group_id)
         AND (workspace.archived_at IS NOT NULL OR work_group.archived_at IS NOT NULL
              OR NOT EXISTS (SELECT 1 FROM workspaces.group_members member
                             WHERE member.group_id = work_group.id
                               AND member.user_id = $3))))
  AND ($5::uuid IS NULL OR link.id > $5)
ORDER BY link.id
LIMIT $6
