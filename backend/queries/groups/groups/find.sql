SELECT id, workspace_id, folder_id, name, key, description, created_at, updated_at, archived_at,
       (SELECT count(*) FROM workspaces.group_members member
        WHERE member.group_id = work_group.id) AS "member_count!",
       workspaces.group_tag_labels(work_group.id) AS "tags!: Json<Vec<TagLabel>>"
FROM workspaces.groups work_group WHERE id = $1
