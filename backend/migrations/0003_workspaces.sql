-- Workspaces, members, folders, feature gates, groups, statuses, tags, todo lists and templates.

-- Week 23c: a membership can cap the global role inside one workspace.
-- 'manage' narrows nothing (the default, so existing behaviour is unchanged);
-- 'edit' keeps view and assigned-task updates; 'view' keeps only viewing.
CREATE TYPE workspaces.workspace_role AS ENUM ('view', 'edit', 'manage');

-- ---------------------------------------------------------------------------
-- Workspaces (the top-level container for all work)
-- ---------------------------------------------------------------------------

CREATE TABLE workspaces.workspaces (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    name        text NOT NULL,
    description text,
    created_by  uuid REFERENCES auth.users (id),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    -- Soft delete: archived workspaces are hidden from members and can be restored.
    archived_at timestamptz,
    -- The story point values tasks may carry, ascending and distinct
    -- (one scale per workspace, so points compare across its groups).
    point_scale integer[] NOT NULL DEFAULT '{1,2,3,5,8,13,21}',
    -- The IANA time zone days are counted in (time totals, date filters).
    -- The application checks it against pg_timezone_names; a CHECK cannot.
    time_zone   text NOT NULL DEFAULT 'UTC',

    CONSTRAINT workspaces_time_zone_length CHECK (char_length(time_zone) BETWEEN 1 AND 64),
    CONSTRAINT workspaces_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 100),
    CONSTRAINT workspaces_description_length CHECK (char_length(description) <= 1000),
    CONSTRAINT workspaces_point_scale_valid CHECK (
        cardinality(point_scale) BETWEEN 1 AND 20
        AND 0 <= ALL (point_scale) AND 100 >= ALL (point_scale)
        AND util.is_strictly_ascending(point_scale)
    )
);

-- Names are unique (case-insensitive) among workspaces that are not archived.
CREATE UNIQUE INDEX workspaces_active_name_key ON workspaces.workspaces (lower(name)) WHERE archived_at IS NULL;

CREATE TRIGGER workspaces_set_updated_at
    BEFORE UPDATE ON workspaces.workspaces
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- Which users may see and work in a workspace. The global role stays on
-- `users`; `workspace_role` can only narrow what that role does here.
CREATE TABLE workspaces.workspace_members (
    workspace_id   uuid NOT NULL REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    user_id        uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    workspace_role workspaces.workspace_role NOT NULL DEFAULT 'manage',
    added_by       uuid REFERENCES auth.users (id),
    added_at       timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (workspace_id, user_id)
);

-- "Which workspaces does this user belong to?" (the primary key covers the reverse).
CREATE INDEX workspace_members_user_idx ON workspaces.workspace_members (user_id, workspace_id);

-- ---------------------------------------------------------------------------
-- Workspace folders (single level between workspace and group; 23d)
-- ---------------------------------------------------------------------------

CREATE TABLE workspaces.workspace_folders (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id),
    name         text NOT NULL,
    position     integer NOT NULL DEFAULT 0,
    created_by   uuid REFERENCES auth.users (id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    archived_at  timestamptz,

    CONSTRAINT workspace_folders_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 100),
    CONSTRAINT workspace_folders_id_workspace_key UNIQUE (id, workspace_id)
);

CREATE UNIQUE INDEX workspace_folders_active_name_key
    ON workspaces.workspace_folders (workspace_id, lower(name)) WHERE archived_at IS NULL;
CREATE INDEX workspace_folders_workspace_idx ON workspaces.workspace_folders (workspace_id, position, id);

CREATE TRIGGER workspace_folders_set_updated_at
    BEFORE UPDATE ON workspaces.workspace_folders
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- ---------------------------------------------------------------------------
-- Groups (teams inside a workspace)
-- ---------------------------------------------------------------------------

CREATE TABLE workspaces.groups (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    -- Workspaces are only soft-deleted, so no cascade: a group never loses its workspace.
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id),
    folder_id    uuid,
    name         text NOT NULL,
    -- Prefix of the group's task keys (`WEB` in `WEB-142`). Set once at
    -- creation and never changed, so task keys stay stable.
    key          text NOT NULL,
    description  text,
    created_by   uuid REFERENCES auth.users (id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    -- Soft delete: archived groups are hidden from members and can be restored by an admin.
    archived_at  timestamptz,

    CONSTRAINT groups_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 100),
    CONSTRAINT groups_key_format CHECK (key ~ '^[A-Z][A-Z0-9]{1,9}$'),
    CONSTRAINT groups_description_length CHECK (char_length(description) <= 1000),
    CONSTRAINT groups_folder_fkey FOREIGN KEY (folder_id, workspace_id)
        REFERENCES workspaces.workspace_folders (id, workspace_id),
    -- Target of the composite foreign key in group_members, which ties a
    -- membership to the group's own workspace.
    CONSTRAINT groups_id_workspace_key UNIQUE (id, workspace_id)
);

-- Names are unique (case-insensitive) among the non-archived groups of a workspace.
CREATE UNIQUE INDEX groups_active_name_key
    ON workspaces.groups (workspace_id, lower(name)) WHERE archived_at IS NULL;

-- Keys are unique per workspace, archived groups included, so a key (and
-- with it every task key) is never reused. Also serves "find task by key".
CREATE UNIQUE INDEX groups_key_key ON workspaces.groups (workspace_id, key);

-- "Groups of this workspace", in id order (the group overview).
CREATE INDEX groups_workspace_idx ON workspaces.groups (workspace_id, id);

CREATE TRIGGER groups_set_updated_at
    BEFORE UPDATE ON workspaces.groups
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- Who belongs to a group. The second foreign key makes the database enforce
-- that only workspace members can be group members, and removing someone from
-- a workspace removes them from all of its groups (ON DELETE CASCADE).
CREATE TABLE workspaces.group_members (
    group_id     uuid NOT NULL,
    workspace_id uuid NOT NULL,
    user_id      uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    added_by     uuid REFERENCES auth.users (id),
    added_at     timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (group_id, user_id),
    CONSTRAINT group_members_group_fkey FOREIGN KEY (group_id, workspace_id)
        REFERENCES workspaces.groups (id, workspace_id) ON DELETE CASCADE,
    CONSTRAINT group_members_workspace_member_fkey FOREIGN KEY (workspace_id, user_id)
        REFERENCES workspaces.workspace_members (workspace_id, user_id) ON DELETE CASCADE
);

-- "Which groups does this user belong to?" (the primary key covers the reverse).
CREATE INDEX group_members_user_idx ON workspaces.group_members (user_id, group_id);
-- Lets the cascade from workspace_members find a user's memberships in one workspace.
CREATE INDEX group_members_workspace_user_idx ON workspaces.group_members (workspace_id, user_id);
CREATE INDEX groups_folder_idx ON workspaces.groups (workspace_id, folder_id, id);

-- ---------------------------------------------------------------------------
-- Custom statuses (each group owns its workflow)
-- ---------------------------------------------------------------------------

-- Fixed categories. They drive progress and reporting; names and colors are free.
CREATE TYPE workspaces.status_category AS ENUM ('not_started', 'active', 'completed', 'cancelled');

CREATE TABLE workspaces.statuses (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    group_id    uuid NOT NULL REFERENCES workspaces.groups (id) ON DELETE CASCADE,
    name        text NOT NULL,
    -- Lowercase `#rrggbb`.
    color       text NOT NULL,
    category    workspaces.status_category NOT NULL,
    -- Board column order within the group (1 = first).
    position    integer NOT NULL,
    -- The status new tasks get. Exactly one per group (index + trigger below).
    is_default  boolean NOT NULL DEFAULT false,
    created_by  uuid REFERENCES auth.users (id),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    -- Soft delete: archived statuses cannot be given to tasks.
    archived_at timestamptz,

    CONSTRAINT statuses_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 50),
    CONSTRAINT statuses_color_format CHECK (color ~ '^#[0-9a-f]{6}$'),
    CONSTRAINT statuses_position_positive CHECK (position > 0),
    -- The default status is always usable, so a group always keeps at least
    -- one non-archived status.
    CONSTRAINT statuses_default_not_archived CHECK (NOT (is_default AND archived_at IS NOT NULL)),
    -- Deferred, so a reorder can rewrite every position in one statement.
    CONSTRAINT statuses_group_position_key UNIQUE (group_id, position) DEFERRABLE INITIALLY DEFERRED,
    -- Target for tasks' composite foreign key (a task's status must be of its own group).
    CONSTRAINT statuses_id_group_key UNIQUE (id, group_id)
);

-- Names are unique per group, ignoring case, archived statuses included.
CREATE UNIQUE INDEX statuses_name_key ON workspaces.statuses (group_id, lower(name));

-- At most one default per group.
CREATE UNIQUE INDEX statuses_one_default_key ON workspaces.statuses (group_id) WHERE is_default;

CREATE TRIGGER statuses_set_updated_at
    BEFORE UPDATE ON workspaces.statuses
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- At least one default per group: checked at commit, so the default can move
-- from one status to another inside a transaction. Skipped when the group
-- itself is gone (cascade delete).
CREATE FUNCTION workspaces.ensure_group_has_default_status() RETURNS trigger AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM workspaces.groups WHERE id = OLD.group_id)
       AND NOT EXISTS (SELECT 1 FROM workspaces.statuses WHERE group_id = OLD.group_id AND is_default) THEN
        RAISE EXCEPTION 'group % has no default status', OLD.group_id
            USING ERRCODE = 'check_violation', CONSTRAINT = 'statuses_group_has_default';
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE CONSTRAINT TRIGGER statuses_group_has_default
    AFTER UPDATE OF is_default OR DELETE ON workspaces.statuses
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW WHEN (OLD.is_default)
    EXECUTE FUNCTION workspaces.ensure_group_has_default_status();

-- Every new group starts with the default workflow. Done in the database so a
-- group can never exist without statuses, however it is created.
CREATE FUNCTION workspaces.seed_group_statuses() RETURNS trigger AS $$
BEGIN
    INSERT INTO workspaces.statuses (group_id, name, color, category, position, is_default, created_by)
    VALUES
        (NEW.id, 'To Do',       '#6b7280', 'not_started', 1, true,  NEW.created_by),
        (NEW.id, 'In Progress', '#3b82f6', 'active',      2, false, NEW.created_by),
        (NEW.id, 'In Review',   '#8b5cf6', 'active',      3, false, NEW.created_by),
        (NEW.id, 'Done',        '#22c55e', 'completed',   4, false, NEW.created_by);
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER groups_seed_statuses
    AFTER INSERT ON workspaces.groups
    FOR EACH ROW EXECUTE FUNCTION workspaces.seed_group_statuses();

-- ---------------------------------------------------------------------------
-- Tags (one tag list per workspace; its tags go on the workspace itself, its
-- groups and its tasks, never on anything elsewhere)
-- ---------------------------------------------------------------------------

CREATE TABLE workspaces.tags (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    -- Workspaces are only soft-deleted, so no cascade.
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id),
    name         text NOT NULL,
    -- Lowercase `#rrggbb`.
    color        text NOT NULL,
    created_by   uuid REFERENCES auth.users (id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT tags_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 30),
    CONSTRAINT tags_color_format CHECK (color ~ '^#[0-9a-f]{6}$'),
    -- Target of the composite foreign keys below: a tag can only be put on
    -- something in its own workspace.
    CONSTRAINT tags_id_workspace_key UNIQUE (id, workspace_id)
);

-- Names are unique per workspace, ignoring case. Also serves the
-- alphabetical tag list.
CREATE UNIQUE INDEX tags_name_key ON workspaces.tags (workspace_id, lower(name));

CREATE TRIGGER tags_set_updated_at
    BEFORE UPDATE ON workspaces.tags
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- Tags on the workspace itself.
CREATE TABLE workspaces.workspace_tags (
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    tag_id       uuid NOT NULL,
    added_by     uuid REFERENCES auth.users (id),
    added_at     timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (workspace_id, tag_id),
    CONSTRAINT workspace_tags_tag_fkey FOREIGN KEY (tag_id, workspace_id)
        REFERENCES workspaces.tags (id, workspace_id) ON DELETE CASCADE
);

-- Tags on groups. Carries the group's workspace so both foreign keys can
-- require the same workspace.
CREATE TABLE workspaces.group_tags (
    group_id     uuid NOT NULL,
    workspace_id uuid NOT NULL,
    tag_id       uuid NOT NULL,
    added_by     uuid REFERENCES auth.users (id),
    added_at     timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (group_id, tag_id),
    CONSTRAINT group_tags_group_fkey FOREIGN KEY (group_id, workspace_id)
        REFERENCES workspaces.groups (id, workspace_id) ON DELETE CASCADE,
    CONSTRAINT group_tags_tag_fkey FOREIGN KEY (tag_id, workspace_id)
        REFERENCES workspaces.tags (id, workspace_id) ON DELETE CASCADE
);

-- "Groups with this tag" (overview filter) and the cascade when a tag is deleted.
CREATE INDEX group_tags_tag_idx ON workspaces.group_tags (tag_id, group_id);
CREATE INDEX workspace_tags_tag_idx ON workspaces.workspace_tags (tag_id);

-- Every new workspace starts with the default tags.
CREATE FUNCTION workspaces.seed_workspace_tags() RETURNS trigger AS $$
BEGIN
    INSERT INTO workspaces.tags (workspace_id, name, color, created_by)
    VALUES
        (NEW.id, 'Bug',     '#ef4444', NEW.created_by),
        (NEW.id, 'Feature', '#3b82f6', NEW.created_by),
        (NEW.id, 'Urgent',  '#f97316', NEW.created_by);
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER workspaces_seed_tags
    AFTER INSERT ON workspaces.workspaces
    FOR EACH ROW EXECUTE FUNCTION workspaces.seed_workspace_tags();

-- The tags a workspace or group carries, as a JSON array of {id, name, color}
-- in alphabetical order. Used inside the queries that load workspaces and
-- groups, so their tags arrive in the same round trip (no extra query per row).

CREATE FUNCTION workspaces.workspace_tag_labels(owner_id uuid) RETURNS jsonb
LANGUAGE sql STABLE AS $$
    SELECT coalesce(
        jsonb_agg(jsonb_build_object('id', tag.id, 'name', tag.name, 'color', tag.color)
                  ORDER BY lower(tag.name), tag.id),
        '[]'::jsonb)
    FROM workspaces.workspace_tags applied
    JOIN workspaces.tags tag ON tag.id = applied.tag_id
    WHERE applied.workspace_id = owner_id
$$;

CREATE FUNCTION workspaces.group_tag_labels(owner_id uuid) RETURNS jsonb
LANGUAGE sql STABLE AS $$
    SELECT coalesce(
        jsonb_agg(jsonb_build_object('id', tag.id, 'name', tag.name, 'color', tag.color)
                  ORDER BY lower(tag.name), tag.id),
        '[]'::jsonb)
    FROM workspaces.group_tags applied
    JOIN workspaces.tags tag ON tag.id = applied.tag_id
    WHERE applied.group_id = owner_id
$$;

-- ---- Week 23c: granular account management ----

-- A fixed set of capabilities a workspace may switch off. Missing rows mean
-- enabled, so existing workspaces need no backfill; writes persist one row per
-- changed feature in the same transaction as its audit event.
CREATE TYPE workspaces.workspace_feature AS ENUM (
    'docs', 'dashboards', 'automations', 'reporting', 'sharing', 'coediting'
);

CREATE TABLE workspaces.workspace_feature_gates (
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    feature      workspaces.workspace_feature NOT NULL,
    enabled      boolean NOT NULL,
    PRIMARY KEY (workspace_id, feature)
);

CREATE FUNCTION workspaces.workspace_feature_enabled(p_workspace uuid, p_feature workspaces.workspace_feature)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT COALESCE(
        (SELECT gate.enabled FROM workspaces.workspace_feature_gates gate
         WHERE gate.workspace_id = p_workspace AND gate.feature = p_feature),
        true
    );
$$;

-- ---- Week 23g: standalone todo lists and templates ----

CREATE TYPE workspaces.template_kind AS ENUM ('task', 'checklist', 'status_set', 'doc', 'todo_list');

CREATE TABLE workspaces.todo_lists (
    id           uuid PRIMARY KEY,
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    name         text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
    description  text CHECK (description IS NULL OR char_length(description) <= 2000),
    created_by   uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    archived_at  timestamptz
);

CREATE INDEX todo_lists_workspace_idx ON workspaces.todo_lists (workspace_id, archived_at, name, id);

CREATE TABLE workspaces.todo_items (
    id           uuid PRIMARY KEY,
    todo_list_id uuid NOT NULL REFERENCES workspaces.todo_lists (id) ON DELETE CASCADE,
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    text         text NOT NULL CHECK (char_length(text) BETWEEN 1 AND 500),
    done         boolean NOT NULL DEFAULT false,
    position     integer NOT NULL CHECK (position > 0),
    created_by   uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    UNIQUE (todo_list_id, position) DEFERRABLE INITIALLY IMMEDIATE
);

CREATE INDEX todo_items_list_idx ON workspaces.todo_items (todo_list_id, position, id);

CREATE TABLE workspaces.templates (
    id           uuid PRIMARY KEY,
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    kind         workspaces.template_kind NOT NULL,
    name         text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
    description  text CHECK (description IS NULL OR char_length(description) <= 2000),
    payload      jsonb NOT NULL,
    created_by   uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    archived_at  timestamptz
);

CREATE INDEX templates_workspace_idx ON workspaces.templates (workspace_id, kind, archived_at, name, id);
