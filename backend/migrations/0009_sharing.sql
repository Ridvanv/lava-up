-- Public links and account grants.

-- ---- Weeks 23a/23b: public links and account grants ----

-- A public link carries only a hash of its 256-bit token. Account grants name
-- one active user. Both resolve to exactly one resource and the same view-only
-- scope; writes stay on the normal authenticated, CSRF-checked REST path.
CREATE TYPE sharing.share_resource_type AS ENUM ('workspace', 'group', 'task', 'doc', 'doc_page');
CREATE TYPE sharing.share_kind AS ENUM ('link', 'grant');
CREATE TYPE sharing.share_scope AS ENUM ('view');

CREATE TABLE sharing.shares (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    kind           sharing.share_kind NOT NULL,
    resource_type  sharing.share_resource_type NOT NULL,
    resource_id    uuid NOT NULL,
    token_hash     bytea,
    grantee_id     uuid REFERENCES auth.users (id),
    scope          sharing.share_scope NOT NULL DEFAULT 'view',
    expires_at     timestamptz,
    revoked_at     timestamptz,
    created_by     uuid NOT NULL REFERENCES auth.users (id),
    created_at     timestamptz NOT NULL DEFAULT clock_timestamp(),
    last_used_at   timestamptz,
    -- Typed audit context captured at creation: resource type/id plus the
    -- owning workspace and group (when one exists).
    details        jsonb NOT NULL DEFAULT '{}'::jsonb,

    CONSTRAINT shares_details_object CHECK (jsonb_typeof(details) = 'object'),
    CONSTRAINT shares_token_hash_size CHECK (token_hash IS NULL OR octet_length(token_hash) = 32),
    CONSTRAINT shares_link_shape CHECK (
        kind <> 'link' OR (token_hash IS NOT NULL AND grantee_id IS NULL)
    ),
    CONSTRAINT shares_grant_shape CHECK (
        kind <> 'grant' OR (token_hash IS NULL AND grantee_id IS NOT NULL)
    ),
    CONSTRAINT shares_expiry_after_creation CHECK (expires_at IS NULL OR expires_at > created_at)
);

CREATE UNIQUE INDEX shares_link_token_key ON sharing.shares (token_hash) WHERE kind = 'link';
CREATE UNIQUE INDEX shares_active_grant_key
    ON sharing.shares (grantee_id, resource_type, resource_id)
    WHERE kind = 'grant' AND revoked_at IS NULL;
CREATE INDEX shares_resource_idx ON sharing.shares (resource_type, resource_id) WHERE revoked_at IS NULL;
CREATE INDEX shares_grantee_idx ON sharing.shares (grantee_id) WHERE kind = 'grant' AND revoked_at IS NULL;

-- A share is usable only while its resource and every archived ancestor are
-- live. Resolution is anonymous, so this is deliberately membership-free.
CREATE FUNCTION sharing.share_resource_is_live(p_type sharing.share_resource_type, p_id uuid)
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
        ELSE false
    END
$$;
