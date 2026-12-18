-- Docs, pages, revisions and the co-editing update log.

-- Docs: pages of Markdown next to the tasks. A doc belongs to a group (its
-- members see it) or to the workspace (its members see it).
CREATE TABLE docs.docs (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id),
    -- NULL for a workspace doc.
    group_id     uuid,
    name         text NOT NULL,
    created_by   uuid REFERENCES auth.users (id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    -- Soft delete: an archived doc is read-only until restored.
    archived_at  timestamptz,

    CONSTRAINT docs_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 100),
    CONSTRAINT docs_id_workspace_key UNIQUE (id, workspace_id),
    CONSTRAINT docs_group_fkey FOREIGN KEY (group_id, workspace_id)
        REFERENCES workspaces.groups (id, workspace_id)
);

-- A tree of pages. Depth 0 is the top level; the depth limit is in the docs module.
CREATE TABLE docs.doc_pages (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    doc_id         uuid NOT NULL,
    workspace_id   uuid NOT NULL,
    parent_page_id uuid,
    depth          integer NOT NULL DEFAULT 0,
    -- Order among siblings (1 = first).
    position       integer NOT NULL,
    title          text NOT NULL,
    -- Markdown source (GitHub-flavoured). Raw HTML is refused by the backend.
    body           text NOT NULL DEFAULT '',
    -- The body's text without markup, for search.
    plain_text     text NOT NULL DEFAULT '',
    -- Every change bumps it. A save names the version it started from.
    version        integer NOT NULL DEFAULT 1,
    created_by     uuid REFERENCES auth.users (id),
    updated_by     uuid REFERENCES auth.users (id),
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    archived_at    timestamptz,
    search_vector  tsvector GENERATED ALWAYS AS (
        setweight(to_tsvector('simple', title), 'A')
        || setweight(to_tsvector('simple', plain_text), 'B')) STORED,

    CONSTRAINT doc_pages_title_length CHECK (char_length(btrim(title)) BETWEEN 1 AND 200),
    CONSTRAINT doc_pages_body_length CHECK (char_length(body) <= 200000),
    CONSTRAINT doc_pages_plain_text_length CHECK (char_length(plain_text) <= 200000),
    CONSTRAINT doc_pages_depth CHECK (depth BETWEEN 0 AND 4),
    CONSTRAINT doc_pages_position_positive CHECK (position > 0),
    CONSTRAINT doc_pages_version_positive CHECK (version > 0),
    CONSTRAINT doc_pages_not_own_parent CHECK (parent_page_id <> id),
    CONSTRAINT doc_pages_sibling_position_key
        UNIQUE NULLS NOT DISTINCT (doc_id, parent_page_id, position) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT doc_pages_id_doc_key UNIQUE (id, doc_id),
    CONSTRAINT doc_pages_id_workspace_key UNIQUE (id, workspace_id),
    CONSTRAINT doc_pages_doc_fkey FOREIGN KEY (doc_id, workspace_id)
        REFERENCES docs.docs (id, workspace_id) ON DELETE CASCADE,
    CONSTRAINT doc_pages_parent_fkey FOREIGN KEY (parent_page_id, doc_id)
        REFERENCES docs.doc_pages (id, doc_id)
);
-- Full-text search over titles and text.
CREATE INDEX doc_pages_search_idx ON docs.doc_pages USING gin (search_vector);
CREATE INDEX doc_pages_doc_idx ON docs.doc_pages (doc_id, parent_page_id, position);

-- A page's earlier versions, one per save (and per restore).
CREATE TABLE docs.doc_page_revisions (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    page_id    uuid NOT NULL REFERENCES docs.doc_pages (id) ON DELETE CASCADE,
    version    integer NOT NULL,
    title      text NOT NULL,
    body       text NOT NULL,
    author_id  uuid REFERENCES auth.users (id),
    created_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT doc_page_revisions_version_key UNIQUE (page_id, version),
    CONSTRAINT doc_page_revisions_body_length CHECK (char_length(body) <= 200000)
);

-- Tasks a page links to (`task:` links in its body), for the task's backlinks.
CREATE TABLE docs.doc_page_task_links (
    page_id      uuid NOT NULL,
    workspace_id uuid NOT NULL,
    task_id      uuid NOT NULL,

    PRIMARY KEY (page_id, task_id),
    CONSTRAINT doc_page_task_links_page_fkey FOREIGN KEY (page_id, workspace_id)
        REFERENCES docs.doc_pages (id, workspace_id) ON DELETE CASCADE,
    CONSTRAINT doc_page_task_links_task_fkey FOREIGN KEY (task_id, workspace_id)
        REFERENCES tasks.tasks (id, workspace_id) ON DELETE CASCADE
);
CREATE INDEX doc_page_task_links_task_idx ON docs.doc_page_task_links (task_id);

-- Users mentioned in a page body (`user:` links).
CREATE TABLE docs.doc_page_user_links (
    page_id      uuid NOT NULL,
    workspace_id uuid NOT NULL,
    user_id      uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    PRIMARY KEY (page_id, user_id),
    CONSTRAINT doc_page_user_links_page_fkey FOREIGN KEY (page_id, workspace_id)
        REFERENCES docs.doc_pages (id, workspace_id) ON DELETE CASCADE
);
CREATE INDEX doc_page_user_links_user_idx ON docs.doc_page_user_links (user_id);

-- Pages linked from a page body (`page:` links).
CREATE TABLE docs.doc_page_page_links (
    page_id        uuid NOT NULL,
    workspace_id   uuid NOT NULL,
    target_page_id uuid NOT NULL,
    PRIMARY KEY (page_id, target_page_id),
    CONSTRAINT doc_page_page_links_page_fkey FOREIGN KEY (page_id, workspace_id)
        REFERENCES docs.doc_pages (id, workspace_id) ON DELETE CASCADE,
    CONSTRAINT doc_page_page_links_target_fkey FOREIGN KEY (target_page_id, workspace_id)
        REFERENCES docs.doc_pages (id, workspace_id) ON DELETE CASCADE
);
CREATE INDEX doc_page_page_links_target_idx ON docs.doc_page_page_links (target_page_id);

-- Week 23n: block projection/snapshot for Notion-style block API.
-- Markdown remains canonical in doc_pages.body; this stores a stable-ID block
-- projection derived from/serialized to Markdown.
CREATE TABLE docs.doc_page_block_snapshots (
    page_id    uuid PRIMARY KEY REFERENCES docs.doc_pages (id) ON DELETE CASCADE,
    version    integer NOT NULL,
    blocks     jsonb NOT NULL DEFAULT '[]'::jsonb,
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT doc_page_block_snapshots_version_positive CHECK (version > 0)
);

-- A page's files (the owner side of attachments.page_id).
ALTER TABLE tasks.attachments ADD CONSTRAINT attachments_page_fkey FOREIGN KEY (page_id, workspace_id)
    REFERENCES docs.doc_pages (id, workspace_id) ON DELETE CASCADE;

-- The one rule for who may see a doc, used by every doc, page and search query.
-- Admins (workspaces.manage, passed as p_sees_all) see every doc. Everyone else
-- needs a non-archived workspace and either workspace membership (a workspace
-- doc) or non-archived group membership (a group doc).
CREATE FUNCTION docs.doc_is_visible(p_doc_id uuid, p_user_id uuid, p_sees_all boolean)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT 1
        FROM docs.docs doc
        JOIN workspaces.workspaces workspace ON workspace.id = doc.workspace_id
        LEFT JOIN workspaces.groups work_group ON work_group.id = doc.group_id
        WHERE doc.id = p_doc_id
          AND (p_sees_all OR (
                workspace.archived_at IS NULL
                AND ((doc.group_id IS NULL AND EXISTS (
                          SELECT 1 FROM workspaces.workspace_members member
                          WHERE member.workspace_id = doc.workspace_id AND member.user_id = p_user_id))
                  OR (work_group.archived_at IS NULL AND EXISTS (
                          SELECT 1 FROM workspaces.group_members member
                          WHERE member.group_id = doc.group_id AND member.user_id = p_user_id))))))
$$;

-- A page and everything below it (the page itself first).
CREATE FUNCTION docs.page_subtree(p_root uuid)
RETURNS TABLE (id uuid, depth integer) LANGUAGE sql STABLE AS $$
    WITH RECURSIVE subtree AS (
        SELECT page.id, page.depth FROM docs.doc_pages page WHERE page.id = p_root
        UNION ALL
        SELECT child.id, child.depth
        FROM docs.doc_pages child JOIN subtree ON child.parent_page_id = subtree.id)
    SELECT subtree.id, subtree.depth FROM subtree
$$;

-- ---- Week 23: real-time co-editing of doc pages ----

-- Every CRDT change is appended once. The sequence is assigned under a page
-- lock by the service; the unique key also makes retries safe.
CREATE TABLE docs.doc_page_updates (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    page_id        uuid NOT NULL REFERENCES docs.doc_pages(id) ON DELETE CASCADE,
    workspace_id   uuid NOT NULL,
    sequence       bigint NOT NULL CHECK (sequence > 0),
    update         bytea NOT NULL,
    author_id      uuid REFERENCES auth.users(id) ON DELETE SET NULL,
    connection_id  uuid NOT NULL,
    created_at     timestamptz NOT NULL DEFAULT clock_timestamp(),
    CONSTRAINT doc_page_updates_unique_sequence UNIQUE (page_id, sequence),
    CONSTRAINT doc_page_updates_size CHECK (octet_length(update) BETWEEN 1 AND 1048576)
);

CREATE INDEX doc_page_updates_page_idx ON docs.doc_page_updates (page_id, sequence);

-- Merged state up to a sequence. Loading a page reads the newest snapshot and
-- only the updates after it; compaction writes a new snapshot every N updates.
CREATE TABLE docs.doc_page_snapshots (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    page_id         uuid NOT NULL REFERENCES docs.doc_pages(id) ON DELETE CASCADE,
    workspace_id    uuid NOT NULL,
    up_to_sequence  bigint NOT NULL CHECK (up_to_sequence >= 0),
    state           bytea NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT clock_timestamp(),
    CONSTRAINT doc_page_snapshots_unique_sequence UNIQUE (page_id, up_to_sequence),
    CONSTRAINT doc_page_snapshots_size CHECK (octet_length(state) BETWEEN 1 AND 5242880)
);

CREATE INDEX doc_page_snapshots_page_idx
    ON docs.doc_page_snapshots (page_id, up_to_sequence DESC);

-- Open editor connections. A page event is delivered only to subscriptions
-- that still pass doc_is_visible; stale rows are deleted on every fan-out.
CREATE TABLE docs.doc_page_subscriptions (
    page_id        uuid NOT NULL REFERENCES docs.doc_pages(id) ON DELETE CASCADE,
    workspace_id   uuid NOT NULL,
    user_id        uuid NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    connection_id  uuid NOT NULL,
    created_at     timestamptz NOT NULL DEFAULT clock_timestamp(),
    last_seen_at   timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (page_id, connection_id)
);

CREATE INDEX doc_page_subscriptions_user_idx ON docs.doc_page_subscriptions (user_id);
