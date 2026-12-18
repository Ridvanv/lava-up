SELECT id, workspace_id, folder_id, name, key, description, created_at, updated_at, archived_at,
       (SELECT count(*) FROM workspaces.group_members member
        WHERE member.group_id = work_group.id) AS "member_count!",
       workspaces.group_tag_labels(work_group.id) AS "tags!: Json<Vec<TagLabel>>"
FROM workspaces.groups work_group
WHERE workspace_id = $1
  AND ($2::uuid IS NULL OR id > $2)
  AND CASE WHEN $4
           THEN (archived_at IS NOT NULL) = $5
           ELSE archived_at IS NULL AND EXISTS (
                SELECT 1 FROM workspaces.group_members member
                WHERE member.group_id = work_group.id AND member.user_id = $3)
      END
  AND ($7::uuid IS NULL OR EXISTS (
       SELECT 1 FROM workspaces.group_tags applied
       WHERE applied.group_id = work_group.id AND applied.tag_id = $7))
ORDER BY id
LIMIT $6
