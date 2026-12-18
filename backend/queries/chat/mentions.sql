WITH spaces AS (
    SELECT space.id, space.name FROM workspaces.workspaces space
    WHERE space.archived_at IS NULL AND ($2 OR EXISTS (
        SELECT 1 FROM workspaces.workspace_members member
        WHERE member.workspace_id = space.id AND member.user_id = $1))
), lists AS (
    SELECT work_group.id, work_group.name, work_group.key, work_group.workspace_id, spaces.name AS space_name
    FROM workspaces.groups work_group JOIN spaces ON spaces.id = work_group.workspace_id
    WHERE work_group.archived_at IS NULL AND ($2 OR EXISTS (
        SELECT 1 FROM workspaces.group_members member
        WHERE member.group_id = work_group.id AND member.user_id = $1))
), found AS (
    (SELECT 'user' AS kind, account.id::text AS ref, account.display_name AS label,
            account.email AS detail, NULL::uuid AS workspace_id, 0 AS rank
     FROM auth.users account
     WHERE account.status = 'active' AND account.display_name ILIKE $3
     ORDER BY lower(account.display_name) LIMIT $4)
    UNION ALL
    (SELECT 'task', task.id::text, lists.key || '-' || task.number || ' ' || task.title,
            lists.space_name || ' / ' || lists.name, task.workspace_id, 1
     FROM tasks.tasks task JOIN lists ON lists.id = task.group_id
     WHERE task.archived_at IS NULL
       AND (task.title ILIKE $3 OR (lists.key || '-' || task.number) ILIKE $3)
     ORDER BY task.updated_at DESC LIMIT $4)
    UNION ALL
    (SELECT 'sprint', sprint.id::text, sprint.name, lists.space_name || ' / ' || lists.name,
            lists.workspace_id, 2
     FROM tasks.sprints sprint JOIN lists ON lists.id = sprint.group_id
     WHERE sprint.name ILIKE $3
     ORDER BY sprint.start_date DESC LIMIT $4)
    UNION ALL
    (SELECT 'doc', doc.id::text, doc.name, spaces.name, doc.workspace_id, 3
     FROM docs.docs doc JOIN spaces ON spaces.id = doc.workspace_id
     WHERE doc.archived_at IS NULL AND doc.name ILIKE $3
       AND (doc.group_id IS NULL OR EXISTS (SELECT 1 FROM lists WHERE lists.id = doc.group_id))
     ORDER BY doc.updated_at DESC LIMIT $4)
    UNION ALL
    (SELECT 'list', lists.id::text, lists.name, lists.space_name, lists.workspace_id, 4
     FROM lists WHERE lists.name ILIKE $3 OR lists.key ILIKE $3
     ORDER BY lower(lists.name) LIMIT $4)
    UNION ALL
    (SELECT 'github', COALESCE(link.ref_url, 'https://github.com/' || link.repo_owner || '/' || link.repo_name),
            link.ref_name, link.repo_owner || '/' || link.repo_name || ' · ' || link.ref_type,
            link.workspace_id, 5
     FROM integrations.task_github_links link
     JOIN tasks.tasks task ON task.id = link.task_id
     JOIN lists ON lists.id = task.group_id
     WHERE link.ref_name ILIKE $3 OR link.repo_name ILIKE $3
     ORDER BY link.created_at DESC LIMIT $4)
)
SELECT kind AS "kind!", ref AS "reference!", label AS "label!", detail, workspace_id
FROM found ORDER BY rank, label
