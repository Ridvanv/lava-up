-- Tasks and everything on them: sprints, epics, fields, checklists, comments, links, files, time and recurrence.

-- ---------------------------------------------------------------------------
-- Sprints (time boxes of a group's work; several may be active at once)
-- ---------------------------------------------------------------------------

CREATE TYPE tasks.sprint_status AS ENUM ('planned', 'active', 'completed');

CREATE TABLE tasks.sprints (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    -- Groups are only soft-deleted (no cascade). Sprints never move between groups.
    group_id     uuid NOT NULL REFERENCES workspaces.groups (id),
    name         text NOT NULL,
    -- The sprint goal (Markdown).
    goal         text,
    start_date   date NOT NULL,
    end_date     date NOT NULL,
    status       tasks.sprint_status NOT NULL DEFAULT 'planned',
    -- Required when a sprint is created. Cleared (not blocked) when the lead
    -- leaves the group, so a membership change never fails on a sprint.
    lead_id      uuid,
    created_by   uuid REFERENCES auth.users (id),
    started_at   timestamptz,
    completed_at timestamptz,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT sprints_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 100),
    CONSTRAINT sprints_goal_length CHECK (char_length(goal) <= 2000),
    CONSTRAINT sprints_dates_order CHECK (start_date <= end_date),
    -- The timestamps always match the status: planned → active → completed.
    CONSTRAINT sprints_status_timestamps CHECK (
        (status = 'planned' AND started_at IS NULL AND completed_at IS NULL)
        OR (status = 'active' AND started_at IS NOT NULL AND completed_at IS NULL)
        OR (status = 'completed' AND started_at IS NOT NULL AND completed_at IS NOT NULL)
    ),
    -- Target of the tasks foreign key, which keeps a task in a sprint of its own group.
    CONSTRAINT sprints_id_group_key UNIQUE (id, group_id),
    -- The lead is a member of the sprint's group.
    CONSTRAINT sprints_lead_fkey FOREIGN KEY (group_id, lead_id)
        REFERENCES workspaces.group_members (group_id, user_id) ON DELETE SET NULL (lead_id)
);

-- Names are unique (case-insensitive) within a group.
CREATE UNIQUE INDEX sprints_name_key ON tasks.sprints (group_id, lower(name));
-- A group's sprints in creation order, optionally by status (the sprint list).
CREATE INDEX sprints_group_status_idx ON tasks.sprints (group_id, status, id);
-- Lets the cascade from group_members find the sprints someone leads.
CREATE INDEX sprints_lead_idx ON tasks.sprints (group_id, lead_id) WHERE lead_id IS NOT NULL;

CREATE TRIGGER sprints_set_updated_at
    BEFORE UPDATE ON tasks.sprints
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- ---------------------------------------------------------------------------
-- Epics (a group's large pieces of work, collecting tasks across sprints)
-- ---------------------------------------------------------------------------

CREATE TABLE tasks.epics (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    -- Groups are only soft-deleted (no cascade). Epics never move between groups.
    group_id    uuid NOT NULL REFERENCES workspaces.groups (id),
    name        text NOT NULL,
    -- Markdown.
    description text,
    -- Lowercase `#rrggbb`.
    color       text NOT NULL,
    start_date  date,
    target_date date,
    created_by  uuid REFERENCES auth.users (id),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    -- Soft delete: archived epics keep their tasks but take no new ones.
    archived_at timestamptz,

    CONSTRAINT epics_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 100),
    CONSTRAINT epics_description_length CHECK (char_length(description) <= 20000),
    CONSTRAINT epics_color_format CHECK (color ~ '^#[0-9a-f]{6}$'),
    CONSTRAINT epics_dates_order CHECK (start_date IS NULL OR target_date IS NULL OR start_date <= target_date),
    -- Target of the tasks foreign key, which keeps a task in an epic of its own group.
    CONSTRAINT epics_id_group_key UNIQUE (id, group_id)
);

-- Names are unique (case-insensitive) among the non-archived epics of a group.
CREATE UNIQUE INDEX epics_active_name_key ON tasks.epics (group_id, lower(name)) WHERE archived_at IS NULL;
-- A group's epics in creation order (the epic list).
CREATE INDEX epics_group_idx ON tasks.epics (group_id, id);

CREATE TRIGGER epics_set_updated_at
    BEFORE UPDATE ON tasks.epics
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- ---------------------------------------------------------------------------
-- Tasks (owned by a group; subtasks are tasks with a parent)
-- ---------------------------------------------------------------------------

CREATE TYPE tasks.task_priority AS ENUM ('urgent', 'high', 'normal', 'low');
CREATE TYPE tasks.task_kind AS ENUM ('task', 'milestone');

-- Last task number handed out per group. A separate row (not a column on
-- groups) so numbering never touches the group row or its updated_at.
-- Numbers are never reused, even after a task is deleted.
CREATE TABLE tasks.task_counters (
    group_id    uuid PRIMARY KEY REFERENCES workspaces.groups (id) ON DELETE CASCADE,
    last_number integer NOT NULL,

    CONSTRAINT task_counters_positive CHECK (last_number > 0)
);

CREATE TABLE tasks.tasks (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    -- The owning group, and its workspace (for the tag foreign key). Tasks
    -- never move between groups.
    group_id       uuid NOT NULL,
    workspace_id   uuid NOT NULL,
    -- The number in the task key (`142` in `WEB-142`), from task_counters.
    number         integer NOT NULL,
    -- Set only on subtasks. Any task of the same group, at any depth.
    parent_task_id uuid,
    -- 0 for top-level tasks, parent's depth + 1 otherwise. Maintained by the
    -- tasks_maintain_tree trigger, never written by the application.
    depth          integer NOT NULL DEFAULT 0,
    -- The sprint the task is planned in; NULL means the group's backlog.
    sprint_id      uuid,
    -- The epic the task belongs to, if any.
    -- Subtasks always share their parent's sprint and epic (tasks_follow_parent_plan).
    epic_id        uuid,
    title          text NOT NULL,
    -- Markdown.
    description    text,
    kind           tasks.task_kind NOT NULL DEFAULT 'task',
    status_id      uuid NOT NULL,
    priority       tasks.task_priority,
    -- The estimate, one of the workspace's point_scale values when it was set.
    story_points   integer,
    -- The time estimate in minutes (set through the time endpoints). Not
    -- rolled up here; the time summary rolls it up over the subtask tree.
    time_estimate_minutes integer,
    start_date     date,
    due_date       date,
    -- Order among siblings (top-level tasks of the group, or subtasks of one
    -- parent). Gap-based: new tasks go to max + gap, a move takes the midpoint
    -- of its neighbours, and siblings are renumbered only when no gap is left.
    position       bigint NOT NULL,
    created_by     uuid REFERENCES auth.users (id),
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    -- Soft delete. Descendants archived together with a task carry its
    -- timestamp, so restoring the task restores exactly those.
    archived_at    timestamptz,
    -- Set on the occurrences of a recurring task (top-level tasks only). The
    -- foreign key to recurrence_series is added after that table exists.
    series_id      uuid,
    occurrence_no  integer,
    -- Full-text search over the title and description (see the search module).
    search_vector  tsvector GENERATED ALWAYS AS (
        setweight(to_tsvector('simple', title), 'A')
        || setweight(to_tsvector('simple', coalesce(description, '')), 'B')) STORED,

    CONSTRAINT tasks_occurrence_pair CHECK ((series_id IS NULL) = (occurrence_no IS NULL)),
    CONSTRAINT tasks_occurrence_positive CHECK (occurrence_no > 0),
    CONSTRAINT tasks_title_length CHECK (char_length(btrim(title)) BETWEEN 1 AND 200),
    CONSTRAINT tasks_description_length CHECK (char_length(description) <= 20000),
    CONSTRAINT tasks_number_positive CHECK (number > 0),
    CONSTRAINT tasks_story_points_range CHECK (story_points BETWEEN 0 AND 100),
    CONSTRAINT tasks_time_estimate_range CHECK (time_estimate_minutes >= 0),
    CONSTRAINT tasks_dates_order CHECK (start_date IS NULL OR due_date IS NULL OR start_date <= due_date),
    CONSTRAINT tasks_not_own_parent CHECK (parent_task_id <> id),
    CONSTRAINT tasks_depth_non_negative CHECK (depth >= 0),
    CONSTRAINT tasks_group_number_key UNIQUE (group_id, number),
    -- Targets of the composite foreign keys of task_tags and task_assignees,
    -- and of the parent foreign key.
    CONSTRAINT tasks_id_workspace_key UNIQUE (id, workspace_id),
    CONSTRAINT tasks_id_group_key UNIQUE (id, group_id),
    -- Groups are only soft-deleted (no cascade).
    CONSTRAINT tasks_group_fkey FOREIGN KEY (group_id, workspace_id)
        REFERENCES workspaces.groups (id, workspace_id),
    -- A task's status is one of its own group's statuses. A status still in
    -- use cannot be deleted.
    CONSTRAINT tasks_status_fkey FOREIGN KEY (status_id, group_id)
        REFERENCES workspaces.statuses (id, group_id) ON DELETE RESTRICT,
    -- The parent is a task of the same group. Deleting a task deletes its
    -- whole subtree.
    CONSTRAINT tasks_parent_fkey FOREIGN KEY (parent_task_id, group_id)
        REFERENCES tasks.tasks (id, group_id) ON DELETE CASCADE,
    -- The sprint is one of the task's own group.
    CONSTRAINT tasks_sprint_fkey FOREIGN KEY (sprint_id, group_id)
        REFERENCES tasks.sprints (id, group_id),
    -- The epic is one of the task's own group.
    CONSTRAINT tasks_epic_fkey FOREIGN KEY (epic_id, group_id)
        REFERENCES tasks.epics (id, group_id)
);

-- Sibling order (top-level tasks of a group, subtasks of a parent).
CREATE INDEX tasks_group_parent_position_idx ON tasks.tasks (group_id, parent_task_id, position, id);
-- Subtasks of a parent (also used by the parent foreign key).
CREATE INDEX tasks_parent_idx ON tasks.tasks (parent_task_id) WHERE parent_task_id IS NOT NULL;
-- Lets a status delete check for tasks using it.
CREATE INDEX tasks_status_idx ON tasks.tasks (status_id);
-- A sprint's tasks (sprint completion; the sprint task list).
CREATE INDEX tasks_sprint_idx ON tasks.tasks (sprint_id) WHERE sprint_id IS NOT NULL;
-- An epic's tasks (epic progress, the epic filter).
CREATE INDEX tasks_epic_idx ON tasks.tasks (epic_id) WHERE epic_id IS NOT NULL;

-- ---------------------------------------------------------------------------
-- Task list links (canonical task appears in other groups; 23e)
-- ---------------------------------------------------------------------------

CREATE TABLE tasks.task_group_links (
    task_id    uuid NOT NULL REFERENCES tasks.tasks (id) ON DELETE CASCADE,
    group_id   uuid NOT NULL REFERENCES workspaces.groups (id) ON DELETE CASCADE,
    created_by uuid REFERENCES auth.users (id),
    created_at timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (task_id, group_id)
);

CREATE INDEX task_group_links_group_idx ON tasks.task_group_links (group_id, task_id);

CREATE TRIGGER tasks_set_updated_at
    BEFORE UPDATE ON tasks.tasks
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- Keeps the subtask tree valid: refuses a parent that is the task itself or
-- one of its descendants (a cycle), and sets `depth` from the parent. The
-- service checks cycles first for a clear `422`; this is the backstop.
CREATE FUNCTION tasks.tasks_maintain_tree() RETURNS trigger AS $$
BEGIN
    IF NEW.parent_task_id IS NULL THEN
        NEW.depth := 0;
        RETURN NEW;
    END IF;
    IF TG_OP = 'UPDATE' AND EXISTS (
        WITH RECURSIVE ancestors AS (
            SELECT id, parent_task_id FROM tasks.tasks WHERE id = NEW.parent_task_id
            UNION ALL
            SELECT task.id, task.parent_task_id
            FROM tasks.tasks task JOIN ancestors ON task.id = ancestors.parent_task_id
        )
        SELECT 1 FROM ancestors WHERE id = NEW.id
    ) THEN
        RAISE EXCEPTION 'task % cannot be moved under its own subtask', NEW.id
            USING ERRCODE = 'check_violation', CONSTRAINT = 'tasks_no_cycle';
    END IF;
    SELECT depth + 1 INTO NEW.depth FROM tasks.tasks WHERE id = NEW.parent_task_id;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER tasks_maintain_tree
    BEFORE INSERT OR UPDATE OF parent_task_id ON tasks.tasks
    FOR EACH ROW EXECUTE FUNCTION tasks.tasks_maintain_tree();

-- After a task moves, its children recompute their depth (which cascades
-- down the subtree through the trigger above).
CREATE FUNCTION tasks.tasks_refresh_child_depths() RETURNS trigger AS $$
BEGIN
    IF NEW.depth IS DISTINCT FROM OLD.depth THEN
        UPDATE tasks.tasks SET parent_task_id = parent_task_id WHERE parent_task_id = NEW.id;
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER tasks_refresh_child_depths
    AFTER UPDATE OF parent_task_id, depth ON tasks.tasks
    FOR EACH ROW EXECUTE FUNCTION tasks.tasks_refresh_child_depths();

-- Subtasks follow their parent's plan: a subtask's sprint_id and epic_id are
-- always copied from its parent, whatever was written. A task that becomes
-- top-level keeps what it had. Completed sprints are a closed record: no task
-- may newly join one (the services check this first for a clear `409`).
CREATE FUNCTION tasks.tasks_follow_parent_plan() RETURNS trigger AS $$
BEGIN
    IF NEW.parent_task_id IS NOT NULL THEN
        SELECT sprint_id, epic_id INTO NEW.sprint_id, NEW.epic_id
        FROM tasks.tasks WHERE id = NEW.parent_task_id;
    END IF;
    IF NEW.sprint_id IS NOT NULL
        AND (TG_OP = 'INSERT' OR NEW.sprint_id IS DISTINCT FROM OLD.sprint_id)
        AND EXISTS (SELECT 1 FROM tasks.sprints WHERE id = NEW.sprint_id AND status = 'completed')
    THEN
        RAISE EXCEPTION 'task % cannot join completed sprint %', NEW.id, NEW.sprint_id
            USING ERRCODE = 'check_violation', CONSTRAINT = 'tasks_sprint_not_completed';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER tasks_follow_parent_plan
    BEFORE INSERT OR UPDATE OF parent_task_id, sprint_id, epic_id ON tasks.tasks
    FOR EACH ROW EXECUTE FUNCTION tasks.tasks_follow_parent_plan();

-- After a task changes sprint or epic, its children follow (which cascades
-- down the subtree through the trigger above).
CREATE FUNCTION tasks.tasks_refresh_child_plans() RETURNS trigger AS $$
BEGIN
    IF NEW.sprint_id IS DISTINCT FROM OLD.sprint_id
        OR NEW.epic_id IS DISTINCT FROM OLD.epic_id
    THEN
        UPDATE tasks.tasks SET sprint_id = NEW.sprint_id, epic_id = NEW.epic_id
        WHERE parent_task_id = NEW.id;
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER tasks_refresh_child_plans
    AFTER UPDATE OF parent_task_id, sprint_id, epic_id ON tasks.tasks
    FOR EACH ROW EXECUTE FUNCTION tasks.tasks_refresh_child_plans();

-- Who works on a task. Carries the task's group so assignees must be members
-- of that group; leaving the group (or its workspace) removes the assignment.
CREATE TABLE tasks.task_assignees (
    task_id     uuid NOT NULL,
    group_id    uuid NOT NULL,
    user_id     uuid NOT NULL,
    assigned_by uuid REFERENCES auth.users (id),
    assigned_at timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (task_id, user_id),
    CONSTRAINT task_assignees_task_fkey FOREIGN KEY (task_id, group_id)
        REFERENCES tasks.tasks (id, group_id) ON DELETE CASCADE,
    CONSTRAINT task_assignees_group_member_fkey FOREIGN KEY (group_id, user_id)
        REFERENCES workspaces.group_members (group_id, user_id) ON DELETE CASCADE
);

-- "My tasks", and the cascade when someone leaves a group.
CREATE INDEX task_assignees_user_idx ON tasks.task_assignees (user_id, task_id);
CREATE INDEX task_assignees_group_user_idx ON tasks.task_assignees (group_id, user_id);

-- Tags on tasks, from the task's workspace tag list.
CREATE TABLE tasks.task_tags (
    task_id      uuid NOT NULL,
    workspace_id uuid NOT NULL,
    tag_id       uuid NOT NULL,
    added_by     uuid REFERENCES auth.users (id),
    added_at     timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (task_id, tag_id),
    CONSTRAINT task_tags_task_fkey FOREIGN KEY (task_id, workspace_id)
        REFERENCES tasks.tasks (id, workspace_id) ON DELETE CASCADE,
    CONSTRAINT task_tags_tag_fkey FOREIGN KEY (tag_id, workspace_id)
        REFERENCES workspaces.tags (id, workspace_id) ON DELETE CASCADE
);

-- "Tasks with this tag" (list filter) and the cascade when a tag is deleted.
CREATE INDEX task_tags_tag_idx ON tasks.task_tags (tag_id, task_id);

-- What happened to a task, recorded from day one so its history is
-- complete. Displayed from Week 12.
CREATE TYPE tasks.task_activity_kind AS ENUM (
    'created',
    'status_changed',
    'assignee_added',
    'assignee_removed',
    'priority_changed',
    'start_date_changed',
    'due_date_changed',
    'due_date_reached',
    'parent_changed',
    'archived',
    'restored',
    'checklist_item_completed',
    'checklist_item_reopened',
    'field_changed',
    'sprint_changed',
    'epic_changed',
    'story_points_changed',
    'title_changed',
    'description_changed',
    'tag_added',
    'tag_removed',
    'comment_added',
    'comment_edited',
    'comment_deleted',
    'link_added',
    'link_removed',
    'attachment_added',
    'attachment_removed',
    'branch_linked',
    'branch_unlinked',
    'github_commit_linked',
    'github_pr_linked'
);

CREATE TABLE tasks.task_activity (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    task_id     uuid NOT NULL REFERENCES tasks.tasks (id) ON DELETE CASCADE,
    kind        tasks.task_activity_kind NOT NULL,
    actor_id    uuid REFERENCES auth.users (id),
    -- The rule whose action made this change, if any.
    automation_id uuid,
    -- 0 for a human change, 1+ for a change made by an automation.
    chain_depth integer NOT NULL DEFAULT 0,
    occurred_at timestamptz NOT NULL DEFAULT now(),
    -- Kind-specific facts, e.g. {"from": ..., "to": ...}.
    details     jsonb NOT NULL DEFAULT '{}'::jsonb,

    CONSTRAINT task_activity_details_is_object CHECK (jsonb_typeof(details) = 'object'),
    CONSTRAINT task_activity_chain_depth_non_negative CHECK (chain_depth >= 0),
    CONSTRAINT task_activity_automation_depth CHECK (
        automation_id IS NULL OR chain_depth > 0)
);

-- A task's history in order.
CREATE INDEX task_activity_task_idx ON tasks.task_activity (task_id, id);
CREATE INDEX task_activity_automation_idx ON tasks.task_activity (automation_id, id);
-- A due-date trigger fires once per task, day and offset, even if the daily
-- job runs twice.
CREATE UNIQUE INDEX task_activity_due_date_key ON tasks.task_activity
    (task_id, (details->>'day'), (details->>'offset_days'))
    WHERE kind = 'due_date_reached';

-- Checklists inside a task (not tasks themselves).
CREATE TABLE tasks.task_checklists (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    task_id    uuid NOT NULL REFERENCES tasks.tasks (id) ON DELETE CASCADE,
    name       text NOT NULL,
    -- Order within the task (1 = first).
    position   integer NOT NULL,
    created_by uuid REFERENCES auth.users (id),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT task_checklists_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 100),
    CONSTRAINT task_checklists_position_positive CHECK (position > 0),
    -- Deferred, so a reorder can rewrite every position in one statement.
    CONSTRAINT task_checklists_task_position_key UNIQUE (task_id, position) DEFERRABLE INITIALLY DEFERRED,
    -- Target of the items' foreign key (an item stays with its checklist's task).
    CONSTRAINT task_checklists_id_task_key UNIQUE (id, task_id)
);

CREATE TRIGGER task_checklists_set_updated_at
    BEFORE UPDATE ON tasks.task_checklists
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- Checklist items, with one level of nested items. Carries the task and its
-- group so the assignee can be required to be a member of the task's group.
CREATE TABLE tasks.task_checklist_items (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    checklist_id   uuid NOT NULL,
    task_id        uuid NOT NULL,
    group_id       uuid NOT NULL,
    -- Set on nested items; the parent is a top-level item of the same checklist.
    parent_item_id uuid,
    text           text NOT NULL,
    done           boolean NOT NULL DEFAULT false,
    done_at        timestamptz,
    done_by        uuid REFERENCES auth.users (id),
    -- A member of the task's group; leaving the group clears it.
    assignee_id    uuid,
    -- Order among siblings (1 = first).
    position       integer NOT NULL,
    created_by     uuid REFERENCES auth.users (id),
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    -- Generated helpers for the one-level nesting rule (foreign key below).
    is_nested        boolean GENERATED ALWAYS AS (parent_item_id IS NOT NULL) STORED,
    parent_is_nested boolean GENERATED ALWAYS AS
        (CASE WHEN parent_item_id IS NULL THEN NULL ELSE false END) STORED,

    CONSTRAINT task_checklist_items_text_length CHECK (char_length(btrim(text)) BETWEEN 1 AND 500),
    CONSTRAINT task_checklist_items_position_positive CHECK (position > 0),
    CONSTRAINT task_checklist_items_done_at CHECK (done = (done_at IS NOT NULL)),
    CONSTRAINT task_checklist_items_sibling_position_key
        UNIQUE NULLS NOT DISTINCT (checklist_id, parent_item_id, position) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT task_checklist_items_id_level_key UNIQUE (id, checklist_id, is_nested),
    CONSTRAINT task_checklist_items_checklist_fkey FOREIGN KEY (checklist_id, task_id)
        REFERENCES tasks.task_checklists (id, task_id) ON DELETE CASCADE,
    CONSTRAINT task_checklist_items_task_fkey FOREIGN KEY (task_id, group_id)
        REFERENCES tasks.tasks (id, group_id) ON DELETE CASCADE,
    -- One level: the parent is a top-level item of the same checklist.
    CONSTRAINT task_checklist_items_parent_fkey FOREIGN KEY (parent_item_id, checklist_id, parent_is_nested)
        REFERENCES tasks.task_checklist_items (id, checklist_id, is_nested) ON DELETE CASCADE,
    CONSTRAINT task_checklist_items_assignee_fkey FOREIGN KEY (group_id, assignee_id)
        REFERENCES workspaces.group_members (group_id, user_id) ON DELETE SET NULL (assignee_id)
);

-- A task's items (counts and limits), and the cascade from group membership.
CREATE INDEX task_checklist_items_task_idx ON tasks.task_checklist_items (task_id);
CREATE INDEX task_checklist_items_assignee_idx ON tasks.task_checklist_items (group_id, assignee_id)
    WHERE assignee_id IS NOT NULL;

CREATE TRIGGER task_checklist_items_set_updated_at
    BEFORE UPDATE ON tasks.task_checklist_items
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- ---------------------------------------------------------------------------
-- Custom fields (defined per group; typed values on the group's tasks)
-- ---------------------------------------------------------------------------

CREATE TYPE tasks.custom_field_kind AS ENUM (
    'text', 'number', 'date', 'checkbox', 'url', 'email', 'dropdown', 'labels', 'user'
);

-- Week 23c: 'manager' fields are absent from responses and writes for callers
-- without workspace-level management rights. Values are never deleted.
CREATE TYPE tasks.field_visibility AS ENUM ('all', 'manager');

CREATE TABLE tasks.custom_fields (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    group_id    uuid NOT NULL REFERENCES workspaces.groups (id) ON DELETE CASCADE,
    name        text NOT NULL,
    -- Fixed at creation (trigger below).
    kind        tasks.custom_field_kind NOT NULL,
    visibility  tasks.field_visibility NOT NULL DEFAULT 'all',
    -- Order within the group (1 = first).
    position    integer NOT NULL,
    created_by  uuid REFERENCES auth.users (id),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    -- Soft delete: hidden from tasks, values kept.
    archived_at timestamptz,

    CONSTRAINT custom_fields_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 50),
    CONSTRAINT custom_fields_position_positive CHECK (position > 0),
    CONSTRAINT custom_fields_group_position_key UNIQUE (group_id, position) DEFERRABLE INITIALLY DEFERRED,
    -- Targets of the values' foreign keys: a value belongs to a field of its
    -- task's group, and has the field's kind.
    CONSTRAINT custom_fields_id_group_key UNIQUE (id, group_id),
    CONSTRAINT custom_fields_id_kind_key UNIQUE (id, kind)
);

-- Names are unique per group, ignoring case, archived fields included.
CREATE UNIQUE INDEX custom_fields_name_key ON tasks.custom_fields (group_id, lower(name));

CREATE TRIGGER custom_fields_set_updated_at
    BEFORE UPDATE ON tasks.custom_fields
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

CREATE FUNCTION tasks.custom_fields_kind_is_fixed() RETURNS trigger AS $$
BEGIN
    IF NEW.kind <> OLD.kind THEN
        RAISE EXCEPTION 'the kind of field % cannot change', OLD.id
            USING ERRCODE = 'check_violation', CONSTRAINT = 'custom_fields_kind_fixed';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER custom_fields_kind_is_fixed
    BEFORE UPDATE OF kind ON tasks.custom_fields
    FOR EACH ROW EXECUTE FUNCTION tasks.custom_fields_kind_is_fixed();

-- Choices of dropdown and labels fields. Renaming one never touches values,
-- which refer to it by id.
CREATE TABLE tasks.custom_field_options (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    field_id   uuid NOT NULL,
    field_kind tasks.custom_field_kind NOT NULL,
    name       text NOT NULL,
    -- Lowercase `#rrggbb`.
    color      text NOT NULL,
    -- Order within the field (1 = first); a dropdown sorts by it.
    position   integer NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT custom_field_options_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 50),
    CONSTRAINT custom_field_options_color_format CHECK (color ~ '^#[0-9a-f]{6}$'),
    CONSTRAINT custom_field_options_position_positive CHECK (position > 0),
    CONSTRAINT custom_field_options_kind CHECK (field_kind IN ('dropdown', 'labels')),
    CONSTRAINT custom_field_options_field_fkey FOREIGN KEY (field_id, field_kind)
        REFERENCES tasks.custom_fields (id, kind) ON DELETE CASCADE,
    CONSTRAINT custom_field_options_field_position_key UNIQUE (field_id, position) DEFERRABLE INITIALLY DEFERRED,
    CONSTRAINT custom_field_options_id_field_key UNIQUE (id, field_id)
);

CREATE UNIQUE INDEX custom_field_options_name_key ON tasks.custom_field_options (field_id, lower(name));

CREATE TRIGGER custom_field_options_set_updated_at
    BEFORE UPDATE ON tasks.custom_field_options
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- One value per task and field (all kinds except labels). Exactly the column
-- of the field's kind is set. `sort_key` (sortable kinds) and `match_key`
-- (equality filters) are derived by the application from the value.
CREATE TABLE tasks.task_field_values (
    task_id      uuid NOT NULL,
    group_id     uuid NOT NULL,
    field_id     uuid NOT NULL,
    kind         tasks.custom_field_kind NOT NULL,
    text_value   text,
    number_value double precision,
    date_value   date,
    bool_value   boolean,
    option_id    uuid,
    user_id      uuid,
    sort_key     bigint,
    match_key    text NOT NULL,
    updated_by   uuid REFERENCES auth.users (id),
    updated_at   timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (task_id, field_id),
    CONSTRAINT task_field_values_not_labels CHECK (kind <> 'labels'),
    CONSTRAINT task_field_values_one_column CHECK (
        (text_value IS NOT NULL) = (kind IN ('text', 'url', 'email'))
        AND (number_value IS NOT NULL) = (kind = 'number')
        AND (date_value IS NOT NULL) = (kind = 'date')
        AND (bool_value IS NOT NULL) = (kind = 'checkbox')
        AND (option_id IS NOT NULL) = (kind = 'dropdown')
        AND (user_id IS NOT NULL) = (kind = 'user')),
    CONSTRAINT task_field_values_sort_key CHECK (
        (sort_key IS NOT NULL) = (kind IN ('number', 'date', 'checkbox', 'dropdown'))),
    CONSTRAINT task_field_values_text_length CHECK (char_length(text_value) <= 5000),
    CONSTRAINT task_field_values_number_finite CHECK (number_value NOT IN ('Infinity', '-Infinity', 'NaN')),
    CONSTRAINT task_field_values_task_fkey FOREIGN KEY (task_id, group_id)
        REFERENCES tasks.tasks (id, group_id) ON DELETE CASCADE,
    CONSTRAINT task_field_values_field_fkey FOREIGN KEY (field_id, group_id)
        REFERENCES tasks.custom_fields (id, group_id) ON DELETE CASCADE,
    CONSTRAINT task_field_values_kind_fkey FOREIGN KEY (field_id, kind)
        REFERENCES tasks.custom_fields (id, kind) ON DELETE CASCADE,
    CONSTRAINT task_field_values_option_fkey FOREIGN KEY (option_id, field_id)
        REFERENCES tasks.custom_field_options (id, field_id) ON DELETE CASCADE,
    -- A user value is a member of the task's group; leaving the group clears it.
    CONSTRAINT task_field_values_user_fkey FOREIGN KEY (group_id, user_id)
        REFERENCES workspaces.group_members (group_id, user_id) ON DELETE CASCADE
);

-- Filters and sorts by a field, and the cascades from options and members.
CREATE INDEX task_field_values_match_idx ON tasks.task_field_values (field_id, match_key);
CREATE INDEX task_field_values_sort_idx ON tasks.task_field_values (field_id, sort_key);
CREATE INDEX task_field_values_option_idx ON tasks.task_field_values (option_id) WHERE option_id IS NOT NULL;
CREATE INDEX task_field_values_user_idx ON tasks.task_field_values (group_id, user_id) WHERE user_id IS NOT NULL;

-- Labels values: one row per chosen option.
CREATE TABLE tasks.task_field_labels (
    task_id   uuid NOT NULL,
    group_id  uuid NOT NULL,
    field_id  uuid NOT NULL,
    kind      tasks.custom_field_kind NOT NULL DEFAULT 'labels',
    option_id uuid NOT NULL,
    -- Labels are replaced as a set; the newest row is the value's conflict
    -- token for Week 23l live field edits (like task_field_values.updated_at).
    updated_at timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (task_id, field_id, option_id),
    CONSTRAINT task_field_labels_kind CHECK (kind = 'labels'),
    CONSTRAINT task_field_labels_task_fkey FOREIGN KEY (task_id, group_id)
        REFERENCES tasks.tasks (id, group_id) ON DELETE CASCADE,
    CONSTRAINT task_field_labels_field_fkey FOREIGN KEY (field_id, group_id)
        REFERENCES tasks.custom_fields (id, group_id) ON DELETE CASCADE,
    CONSTRAINT task_field_labels_kind_fkey FOREIGN KEY (field_id, kind)
        REFERENCES tasks.custom_fields (id, kind) ON DELETE CASCADE,
    CONSTRAINT task_field_labels_option_fkey FOREIGN KEY (option_id, field_id)
        REFERENCES tasks.custom_field_options (id, field_id) ON DELETE CASCADE
);

CREATE INDEX task_field_labels_filter_idx ON tasks.task_field_labels (field_id, option_id);
CREATE INDEX task_field_labels_option_idx ON tasks.task_field_labels (option_id);

-- A task's values of active fields as a JSON array of {field_id, kind,
-- value, sort_key} in field order (labels: a list of option ids in option
-- order). Loaded inside the query that loads the task.
-- `include_manager` keeps manager-only fields (Week 23c); callers without
-- that workspace cap pass false so hidden fields never reach a response.
CREATE FUNCTION tasks.task_field_value_labels(owner_id uuid, include_manager boolean) RETURNS jsonb
LANGUAGE sql STABLE AS $$
    SELECT coalesce(jsonb_agg(entry.body ORDER BY entry.position, entry.field_id), '[]'::jsonb)
    FROM (
        SELECT field.position, field.id AS field_id,
               jsonb_build_object(
                   'field_id', field.id, 'kind', field.kind, 'sort_key', stored.sort_key,
                   'value', CASE field.kind
                       WHEN 'number' THEN to_jsonb(stored.number_value)
                       WHEN 'date' THEN to_jsonb(stored.date_value)
                       WHEN 'checkbox' THEN to_jsonb(stored.bool_value)
                       WHEN 'dropdown' THEN to_jsonb(stored.option_id)
                       WHEN 'user' THEN to_jsonb(stored.user_id)
                       ELSE to_jsonb(stored.text_value) END) AS body
        FROM tasks.task_field_values stored
        JOIN tasks.custom_fields field ON field.id = stored.field_id
        WHERE stored.task_id = owner_id AND field.archived_at IS NULL
          AND ($2 OR field.visibility <> 'manager'::tasks.field_visibility)
        UNION ALL
        SELECT field.position, field.id,
               jsonb_build_object(
                   'field_id', field.id, 'kind', field.kind, 'sort_key', NULL,
                   'value', jsonb_agg(chosen.option_id ORDER BY choice.position, choice.id))
        FROM tasks.task_field_labels chosen
        JOIN tasks.custom_fields field ON field.id = chosen.field_id
        JOIN tasks.custom_field_options choice ON choice.id = chosen.option_id
        WHERE chosen.task_id = owner_id AND field.archived_at IS NULL
          AND ($2 OR field.visibility <> 'manager'::tasks.field_visibility)
        GROUP BY field.id, field.position, field.kind
    ) entry
$$;

-- A task's tags and assignees as JSON arrays, loaded inside the query that
-- loads the task (no extra query per row).

CREATE FUNCTION tasks.task_tag_labels(owner_id uuid) RETURNS jsonb
LANGUAGE sql STABLE AS $$
    SELECT coalesce(
        jsonb_agg(jsonb_build_object('id', tag.id, 'name', tag.name, 'color', tag.color)
                  ORDER BY lower(tag.name), tag.id),
        '[]'::jsonb)
    FROM tasks.task_tags applied
    JOIN workspaces.tags tag ON tag.id = applied.tag_id
    WHERE applied.task_id = owner_id
$$;

CREATE FUNCTION tasks.task_assignee_labels(owner_id uuid) RETURNS jsonb
LANGUAGE sql STABLE AS $$
    SELECT coalesce(
        jsonb_agg(jsonb_build_object('user_id', account.id, 'display_name', account.display_name)
                  ORDER BY lower(account.display_name), account.id),
        '[]'::jsonb)
    FROM tasks.task_assignees assignee
    JOIN auth.users account ON account.id = assignee.user_id
    WHERE assignee.task_id = owner_id
$$;

-- What a completed sprint achieved, recorded when it was completed (its
-- unfinished tasks leave it then, so this cannot be recomputed later).
-- Counts and points cover every non-archived task of the sprint at that
-- moment, subtasks included.
CREATE TABLE tasks.sprint_completions (
    sprint_id          uuid PRIMARY KEY REFERENCES tasks.sprints (id) ON DELETE CASCADE,
    total_tasks        integer NOT NULL,
    completed_tasks    integer NOT NULL,
    cancelled_tasks    integer NOT NULL,
    total_points       integer NOT NULL,
    completed_points   integer NOT NULL,
    -- Unfinished work that left the sprint, and where it went (NULL: the backlog).
    moved_tasks        integer NOT NULL,
    moved_points       integer NOT NULL,
    moved_to_sprint_id uuid REFERENCES tasks.sprints (id),
    completed_by       uuid REFERENCES auth.users (id),

    CONSTRAINT sprint_completions_counts CHECK (
        completed_tasks + cancelled_tasks + moved_tasks <= total_tasks
        AND least(total_tasks, completed_tasks, cancelled_tasks, moved_tasks) >= 0
        AND completed_points + moved_points <= total_points
        AND least(total_points, completed_points, moved_points) >= 0
    )
);

-- Tasks and story points per status category of a sprint's or an epic's
-- non-archived tasks, subtasks included (pass exactly one id):
-- {"tasks": {"not_started": n, ...}, "points": {...}}. Unestimated tasks add
-- no points.
CREATE FUNCTION tasks.plan_progress(sprint uuid, epic uuid) RETURNS jsonb
LANGUAGE sql STABLE AS $$
    SELECT jsonb_build_object(
        'tasks', jsonb_build_object(
            'not_started', count(*) FILTER (WHERE status.category = 'not_started'),
            'active', count(*) FILTER (WHERE status.category = 'active'),
            'completed', count(*) FILTER (WHERE status.category = 'completed'),
            'cancelled', count(*) FILTER (WHERE status.category = 'cancelled')),
        'points', jsonb_build_object(
            'not_started', coalesce(sum(task.story_points) FILTER (WHERE status.category = 'not_started'), 0),
            'active', coalesce(sum(task.story_points) FILTER (WHERE status.category = 'active'), 0),
            'completed', coalesce(sum(task.story_points) FILTER (WHERE status.category = 'completed'), 0),
            'cancelled', coalesce(sum(task.story_points) FILTER (WHERE status.category = 'cancelled'), 0)))
    FROM tasks.tasks task JOIN workspaces.statuses status ON status.id = task.status_id
    WHERE task.archived_at IS NULL
      AND (task.sprint_id = sprint OR task.epic_id = epic)
$$;

-- Week 19: one definition of which tasks an overview covers. Subtasks are
-- included at every depth; a NULL filter means no restriction. `is_leaf`
-- marks tasks without non-archived subtasks, which is what field totals use so
-- a parent's own value is never counted next to its children's.
CREATE FUNCTION tasks.scope_tasks(
    scope_kind text, scope_id uuid,
    sprint_filter uuid, epic_filter uuid, assignee_filter uuid, tag_filter uuid,
    kind_filter tasks.task_kind
) RETURNS TABLE (task_id uuid, group_id uuid, estimate_minutes integer, is_leaf boolean)
LANGUAGE sql STABLE AS $$
    SELECT task.id, task.group_id, task.time_estimate_minutes,
           NOT EXISTS (
               SELECT 1 FROM tasks.tasks child
               WHERE child.parent_task_id = task.id AND child.archived_at IS NULL)
    FROM tasks.tasks task
    WHERE task.archived_at IS NULL
      AND CASE scope_kind
              WHEN 'group' THEN task.group_id = scope_id
              WHEN 'workspace' THEN task.workspace_id = scope_id
              WHEN 'sprint' THEN task.sprint_id = scope_id
              WHEN 'epic' THEN task.epic_id = scope_id
              ELSE false
          END
      AND (sprint_filter IS NULL OR task.sprint_id = sprint_filter)
      AND (epic_filter IS NULL OR task.epic_id = epic_filter)
      AND (assignee_filter IS NULL OR EXISTS (
          SELECT 1 FROM tasks.task_assignees assignee
          WHERE assignee.task_id = task.id AND assignee.user_id = assignee_filter))
      AND (tag_filter IS NULL OR EXISTS (
          SELECT 1 FROM tasks.task_tags applied
          WHERE applied.task_id = task.id AND applied.tag_id = tag_filter))
      AND (kind_filter IS NULL OR task.kind = kind_filter)
$$;

-- The same progress shape as `plan_progress`, for any overview scope. Both
-- functions use status categories, so dashboards never invent a second rule.
CREATE FUNCTION tasks.scope_progress(
    scope_kind text, scope_id uuid,
    sprint_filter uuid, epic_filter uuid, assignee_filter uuid, tag_filter uuid,
    kind_filter tasks.task_kind
) RETURNS jsonb
LANGUAGE sql STABLE AS $$
    SELECT jsonb_build_object(
        'tasks', jsonb_build_object(
            'not_started', count(*) FILTER (WHERE status.category = 'not_started'),
            'active', count(*) FILTER (WHERE status.category = 'active'),
            'completed', count(*) FILTER (WHERE status.category = 'completed'),
            'cancelled', count(*) FILTER (WHERE status.category = 'cancelled')),
        'points', jsonb_build_object(
            'not_started', coalesce(sum(task.story_points) FILTER (WHERE status.category = 'not_started'), 0),
            'active', coalesce(sum(task.story_points) FILTER (WHERE status.category = 'active'), 0),
            'completed', coalesce(sum(task.story_points) FILTER (WHERE status.category = 'completed'), 0),
            'cancelled', coalesce(sum(task.story_points) FILTER (WHERE status.category = 'cancelled'), 0)))
    FROM tasks.scope_tasks(scope_kind, scope_id, sprint_filter, epic_filter, assignee_filter, tag_filter, kind_filter) scoped
    JOIN tasks.tasks task ON task.id = scoped.task_id
    JOIN workspaces.statuses status ON status.id = task.status_id
$$;

-- ---------------------------------------------------------------------------
-- Collaboration on tasks: comments, mentions, watchers and links
-- ---------------------------------------------------------------------------

CREATE TABLE tasks.task_comments (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    task_id    uuid NOT NULL REFERENCES tasks.tasks (id) ON DELETE CASCADE,
    -- Kept when the author's account goes (comments are part of the record).
    author_id  uuid REFERENCES auth.users (id),
    -- Markdown. Mentions are written as `<@user-id>`.
    body       text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    -- Set when the author edits the comment.
    edited_at  timestamptz,

    CONSTRAINT task_comments_body_length CHECK (char_length(btrim(body)) BETWEEN 1 AND 10000),
    -- Target of the attachments foreign key, which keeps a comment's files on its own task.
    CONSTRAINT task_comments_id_task_key UNIQUE (id, task_id)
);

-- A task's comments in order.
CREATE INDEX task_comments_task_idx ON tasks.task_comments (task_id, id);

-- Users mentioned in a comment who could see its task when it was written.
CREATE TABLE tasks.comment_mentions (
    comment_id uuid NOT NULL REFERENCES tasks.task_comments (id) ON DELETE CASCADE,
    user_id    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,

    PRIMARY KEY (comment_id, user_id)
);

-- "Where was I mentioned?" (Week 20 notifications).
CREATE INDEX comment_mentions_user_idx ON tasks.comment_mentions (user_id, comment_id);

-- Who follows a task. Like assignees, only members of the task's group, and
-- leaving the group (or its workspace) stops following its tasks.
CREATE TABLE tasks.task_watchers (
    task_id  uuid NOT NULL,
    group_id uuid NOT NULL,
    user_id  uuid NOT NULL,
    added_at timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (task_id, user_id),
    CONSTRAINT task_watchers_task_fkey FOREIGN KEY (task_id, group_id)
        REFERENCES tasks.tasks (id, group_id) ON DELETE CASCADE,
    CONSTRAINT task_watchers_group_member_fkey FOREIGN KEY (group_id, user_id)
        REFERENCES workspaces.group_members (group_id, user_id) ON DELETE CASCADE
);

-- "Tasks I watch", and the cascade when someone leaves a group.
CREATE INDEX task_watchers_user_idx ON tasks.task_watchers (user_id, task_id);
CREATE INDEX task_watchers_group_user_idx ON tasks.task_watchers (group_id, user_id);

-- `blocks`: the source must be done before the target (the timeline's
-- dependencies); "blocked by" is the same row seen from the target.
-- `relates_to` has no direction.
CREATE TYPE tasks.task_link_kind AS ENUM ('blocks', 'relates_to');

CREATE TABLE tasks.task_links (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    workspace_id   uuid NOT NULL,
    source_task_id uuid NOT NULL,
    target_task_id uuid NOT NULL,
    kind           tasks.task_link_kind NOT NULL,
    created_by     uuid REFERENCES auth.users (id),
    created_at     timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT task_links_not_self CHECK (source_task_id <> target_task_id),
    -- Both tasks are in the link's workspace (groups may differ).
    CONSTRAINT task_links_source_fkey FOREIGN KEY (source_task_id, workspace_id)
        REFERENCES tasks.tasks (id, workspace_id) ON DELETE CASCADE,
    CONSTRAINT task_links_target_fkey FOREIGN KEY (target_task_id, workspace_id)
        REFERENCES tasks.tasks (id, workspace_id) ON DELETE CASCADE
);

-- One link of a kind per pair of tasks, in either direction (so "A blocks B"
-- and "B blocks A" cannot both exist, and "relates to" is stored once).
CREATE UNIQUE INDEX task_links_pair_key ON tasks.task_links
    (least(source_task_id, target_task_id), greatest(source_task_id, target_task_id), kind);
-- A task's links from either side.
CREATE INDEX task_links_source_idx ON tasks.task_links (source_task_id, id);
CREATE INDEX task_links_target_idx ON tasks.task_links (target_task_id, id);

-- ---------------------------------------------------------------------------
-- Attachments: files on tasks and comments. Metadata here; the bytes live in
-- the object store under `object_key`.
-- ---------------------------------------------------------------------------

CREATE TABLE tasks.attachments (
    -- Chosen by the backend before the upload, so the object key exists first.
    id              uuid PRIMARY KEY,
    -- The task's workspace, for the per-workspace quota.
    workspace_id    uuid NOT NULL,
    -- Set for a task's or comment's file; NULL for a doc page's file.
    task_id         uuid,
    -- Set for a doc page's file (the foreign key is added with the docs tables).
    page_id         uuid,
    -- Set when the file belongs to a comment (of the same task).
    comment_id      uuid,
    -- As uploaded, only shown and used for the download name.
    filename        text NOT NULL,
    -- Detected from the bytes, never taken from the client.
    content_type    text NOT NULL,
    size_bytes      bigint NOT NULL,
    checksum_sha256 text NOT NULL,
    object_key      text NOT NULL,
    uploaded_by     uuid REFERENCES auth.users (id),
    created_at      timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT attachments_filename_length CHECK (char_length(filename) BETWEEN 1 AND 255),
    CONSTRAINT attachments_size_positive CHECK (size_bytes > 0),
    CONSTRAINT attachments_one_owner CHECK ((task_id IS NULL) <> (page_id IS NULL)),
    CONSTRAINT attachments_comment_on_task CHECK (comment_id IS NULL OR task_id IS NOT NULL),
    CONSTRAINT attachments_checksum_format CHECK (checksum_sha256 ~ '^[0-9a-f]{64}$'),
    CONSTRAINT attachments_object_key_key UNIQUE (object_key),
    -- The task is in the attachment's workspace; deleting it deletes its files' rows.
    CONSTRAINT attachments_task_fkey FOREIGN KEY (task_id, workspace_id)
        REFERENCES tasks.tasks (id, workspace_id) ON DELETE CASCADE,
    -- A comment's files belong to the comment's own task.
    CONSTRAINT attachments_comment_fkey FOREIGN KEY (comment_id, task_id)
        REFERENCES tasks.task_comments (id, task_id) ON DELETE CASCADE
);

-- A task's files in order, and the cascade from tasks.
CREATE INDEX attachments_task_idx ON tasks.attachments (task_id, id);
-- A comment's files, and the cascade from comments.
CREATE INDEX attachments_comment_idx ON tasks.attachments (comment_id) WHERE comment_id IS NOT NULL;
-- The workspace's total size (quota check).
CREATE INDEX attachments_workspace_idx ON tasks.attachments (workspace_id) INCLUDE (size_bytes);

-- Time spent on tasks. A running timer is an entry without an end.
CREATE TABLE tasks.time_entries (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    task_id    uuid NOT NULL,
    -- Kept with the task's group for the composite foreign key below.
    group_id   uuid NOT NULL,
    -- Whoever logged the time. Not a group member check: anyone who can see
    -- the task (admins see every group) may log time on it.
    user_id    uuid NOT NULL REFERENCES auth.users (id),
    started_at timestamptz NOT NULL,
    -- NULL while the timer runs.
    ended_at   timestamptz,
    note       text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT time_entries_order CHECK (ended_at IS NULL OR ended_at > started_at),
    CONSTRAINT time_entries_note_length CHECK (char_length(note) <= 500),
    -- Deleting a task deletes its time entries.
    CONSTRAINT time_entries_task_fkey FOREIGN KEY (task_id, group_id)
        REFERENCES tasks.tasks (id, group_id) ON DELETE CASCADE
);
-- At most one running timer per user; starting another stops the first.
CREATE UNIQUE INDEX time_entries_one_running_per_user ON tasks.time_entries (user_id) WHERE ended_at IS NULL;
-- A task's entries, and the time summary over its subtree.
CREATE INDEX time_entries_task_idx ON tasks.time_entries (task_id);
-- "My time" for a date range.
CREATE INDEX time_entries_user_started_idx ON tasks.time_entries (user_id, started_at);

-- Recurring tasks. A series is a rule plus the chain of its occurrences: each
-- occurrence is a top-level task; the next one copies the latest.
CREATE TYPE tasks.recurrence_unit AS ENUM ('day', 'week', 'month', 'year');
-- on_complete: the next occurrence is created when this one is completed.
-- on_schedule: the next one is created on its own date, whatever its status.
CREATE TYPE tasks.recurrence_mode AS ENUM ('on_complete', 'on_schedule');

CREATE TABLE tasks.recurrence_series (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    workspace_id    uuid NOT NULL,
    group_id        uuid NOT NULL,
    -- The latest occurrence; the next one is copied from it. NULL once that
    -- task is deleted, which ends the series.
    latest_task_id  uuid,
    mode            tasks.recurrence_mode NOT NULL,
    unit            tasks.recurrence_unit NOT NULL,
    -- Every N days, weeks, months or years.
    every           integer NOT NULL,
    -- Week rules: ISO weekdays, 1 = Monday to 7 = Sunday.
    weekdays        smallint[],
    -- Month rules: the day of the month (clamped to the month's last day).
    month_day       smallint,
    -- The last date an occurrence may have, and the most occurrences in all.
    ends_on         date,
    max_occurrences integer,
    -- Whether the subtasks are copied into each occurrence.
    copy_subtasks   boolean NOT NULL DEFAULT false,
    -- Occurrences created so far, the first one included.
    occurrences     integer NOT NULL DEFAULT 1,
    -- Bumped whenever the rule is set again. Jobs carry the version they were
    -- queued for, so a job of an older rule does nothing.
    schedule_version integer NOT NULL DEFAULT 1,
    -- Set when the series is stopped by a user or ends by its rule.
    stopped_at      timestamptz,
    created_by      uuid REFERENCES auth.users (id),
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT recurrence_series_every_range CHECK (every BETWEEN 1 AND 99),
    CONSTRAINT recurrence_series_version_positive CHECK (schedule_version >= 1),
    CONSTRAINT recurrence_series_weekdays_range CHECK (weekdays IS NULL OR weekdays <@ ARRAY[1, 2, 3, 4, 5, 6, 7]::smallint[]),
    CONSTRAINT recurrence_series_rule_shape CHECK (
        (unit = 'week') = (weekdays IS NOT NULL)
        AND (unit = 'month') = (month_day IS NOT NULL)
        AND (month_day IS NULL OR month_day BETWEEN 1 AND 31)),
    CONSTRAINT recurrence_series_max_occurrences CHECK (max_occurrences IS NULL OR max_occurrences BETWEEN 1 AND 1000),
    CONSTRAINT recurrence_series_occurrences CHECK (
        occurrences >= 1 AND (max_occurrences IS NULL OR occurrences <= max_occurrences)),
    -- Target of the occurrences' foreign key.
    CONSTRAINT recurrence_series_id_group_key UNIQUE (id, group_id),
    CONSTRAINT recurrence_series_group_fkey FOREIGN KEY (group_id, workspace_id)
        REFERENCES workspaces.groups (id, workspace_id),
    CONSTRAINT recurrence_series_latest_fkey FOREIGN KEY (latest_task_id, group_id)
        REFERENCES tasks.tasks (id, group_id) ON DELETE SET NULL (latest_task_id)
);

-- Closes the cycle between tasks and recurrence_series. An occurrence is in
-- its series' group, and a series has one occurrence per number.
ALTER TABLE tasks.tasks ADD CONSTRAINT tasks_series_fkey FOREIGN KEY (series_id, group_id)
    REFERENCES tasks.recurrence_series (id, group_id);
CREATE UNIQUE INDEX tasks_series_occurrence_key ON tasks.tasks (series_id, occurrence_no)
    WHERE series_id IS NOT NULL;
CREATE INDEX tasks_search_idx ON tasks.tasks USING gin (search_vector);
CREATE INDEX attachments_page_idx ON tasks.attachments (page_id, id) WHERE page_id IS NOT NULL;

-- The one rule for who may see a task, used by search and by doc links. The
-- same rule as the task service: admins see every task; anyone else needs a
-- non-archived workspace and group, and membership of the task's group.
CREATE FUNCTION tasks.task_is_visible(p_task_id uuid, p_user_id uuid, p_sees_all boolean)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT 1
        FROM tasks.tasks task
        JOIN workspaces.groups work_group ON work_group.id = task.group_id
        JOIN workspaces.workspaces workspace ON workspace.id = task.workspace_id
        WHERE task.id = p_task_id
          AND (p_sees_all OR (
                workspace.archived_at IS NULL
                AND work_group.archived_at IS NULL
                AND EXISTS (
                    SELECT 1 FROM workspaces.group_members member
                    WHERE member.group_id = work_group.id AND member.user_id = p_user_id))))
$$;
