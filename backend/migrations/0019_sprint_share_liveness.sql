-- A shared sprint is live while it exists and its group and workspace are not archived
-- (sprints are never archived themselves). Same function as 0009, plus the 'sprint' case.
CREATE OR REPLACE FUNCTION sharing.share_resource_is_live(p_type sharing.share_resource_type, p_id uuid)
RETURNS boolean LANGUAGE sql STABLE AS $$
    WITH RECURSIVE task_ancestors AS (
        SELECT task.id, task.parent_task_id, task.archived_at
        FROM tasks.tasks task WHERE task.id = p_id
        UNION ALL
        SELECT parent.id, parent.parent_task_id, parent.archived_at
        FROM tasks.tasks parent JOIN task_ancestors child ON parent.id = child.parent_task_id
    ), page_ancestors AS (
        SELECT page.id, page.parent_page_id, page.archived_at
        FROM docs.doc_pages page WHERE page.id = p_id
        UNION ALL
        SELECT parent.id, parent.parent_page_id, parent.archived_at
        FROM docs.doc_pages parent JOIN page_ancestors child ON parent.id = child.parent_page_id
    )
    SELECT CASE p_type
        WHEN 'workspace' THEN EXISTS (
            SELECT 1 FROM workspaces.workspaces workspace
            WHERE workspace.id = p_id AND workspace.archived_at IS NULL)
        WHEN 'group' THEN EXISTS (
            SELECT 1 FROM workspaces.groups work_group
            JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
            WHERE work_group.id = p_id AND work_group.archived_at IS NULL
              AND workspace.archived_at IS NULL)
        WHEN 'task' THEN
            NOT EXISTS (SELECT 1 FROM task_ancestors WHERE archived_at IS NOT NULL)
            AND EXISTS (
                SELECT 1 FROM tasks.tasks task
                JOIN workspaces.groups work_group ON work_group.id = task.group_id
                JOIN workspaces.workspaces workspace ON workspace.id = task.workspace_id
                WHERE task.id = p_id AND work_group.archived_at IS NULL
                  AND workspace.archived_at IS NULL)
        WHEN 'doc' THEN EXISTS (
            SELECT 1 FROM docs.docs doc
            JOIN workspaces.workspaces workspace ON workspace.id = doc.workspace_id
            LEFT JOIN workspaces.groups work_group ON work_group.id = doc.group_id
            WHERE doc.id = p_id AND doc.archived_at IS NULL
              AND workspace.archived_at IS NULL
              AND (doc.group_id IS NULL OR work_group.archived_at IS NULL))
        WHEN 'doc_page' THEN
            NOT EXISTS (SELECT 1 FROM page_ancestors WHERE archived_at IS NOT NULL)
            AND EXISTS (
                SELECT 1 FROM docs.doc_pages page
                JOIN docs.docs doc ON doc.id = page.doc_id
                JOIN workspaces.workspaces workspace ON workspace.id = doc.workspace_id
                LEFT JOIN workspaces.groups work_group ON work_group.id = doc.group_id
                WHERE page.id = p_id AND doc.archived_at IS NULL
                  AND workspace.archived_at IS NULL
                  AND (doc.group_id IS NULL OR work_group.archived_at IS NULL))
        WHEN 'sprint' THEN EXISTS (
            SELECT 1 FROM tasks.sprints sprint
            JOIN workspaces.groups work_group ON work_group.id = sprint.group_id
            JOIN workspaces.workspaces workspace ON workspace.id = work_group.workspace_id
            WHERE sprint.id = p_id AND work_group.archived_at IS NULL
              AND workspace.archived_at IS NULL)
        ELSE false
    END
$$;
