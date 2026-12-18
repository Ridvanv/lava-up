SELECT work_group.id, work_group.workspace_id, work_group.folder_id, work_group.name,
       work_group.key, work_group.description,
       work_group.created_at, work_group.updated_at, work_group.archived_at,
       (SELECT count(*) FROM workspaces.group_members member
        WHERE member.group_id = work_group.id) AS "member_count!",
       workspaces.group_tag_labels(work_group.id) AS "tags!: Json<Vec<TagLabel>>",
       workspace.archived_at IS NOT NULL AS "workspace_archived!"
FROM workspaces.groups work_group
JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
WHERE work_group.id = $1
  AND ($3 OR (workspace.archived_at IS NULL AND work_group.archived_at IS NULL
       AND EXISTS (SELECT 1 FROM workspaces.group_members member
                   WHERE member.group_id = work_group.id AND member.user_id = $2)))
FOR UPDATE OF work_group FOR SHARE OF workspace
