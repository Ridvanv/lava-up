-- Saved dashboards and their widgets.

-- ---- Week 21: user-configurable dashboards ----

CREATE TYPE dashboards.dashboard_visibility AS ENUM ('private', 'workspace', 'group');

CREATE TYPE dashboards.dashboard_widget_kind AS ENUM (
    'status_breakdown', 'workload', 'sprint_burndown', 'time_tracked',
    'custom_field_summary', 'task_list', 'note'
);

CREATE TABLE dashboards.dashboards (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces(id) ON DELETE CASCADE,
    group_id     uuid REFERENCES workspaces.groups(id) ON DELETE CASCADE,
    owner_id     uuid NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    visibility   dashboards.dashboard_visibility NOT NULL DEFAULT 'private',
    name         varchar(100) NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT clock_timestamp(),
    updated_at   timestamptz NOT NULL DEFAULT clock_timestamp(),
    archived_at  timestamptz,
    CONSTRAINT dashboards_name_check CHECK (char_length(btrim(name)) BETWEEN 1 AND 100),
    CONSTRAINT dashboards_group_check CHECK (
        (visibility = 'group' AND group_id IS NOT NULL)
        OR (visibility <> 'group' AND group_id IS NULL))
);

CREATE TABLE dashboards.dashboard_widgets (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    dashboard_id  uuid NOT NULL REFERENCES dashboards.dashboards(id) ON DELETE CASCADE,
    kind          dashboards.dashboard_widget_kind NOT NULL,
    title         varchar(100) NOT NULL,
    x             integer NOT NULL,
    y             integer NOT NULL,
    width         integer NOT NULL,
    height        integer NOT NULL,
    configuration jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at    timestamptz NOT NULL DEFAULT clock_timestamp(),
    updated_at    timestamptz NOT NULL DEFAULT clock_timestamp(),
    CONSTRAINT dashboard_widgets_title_check CHECK (char_length(btrim(title)) BETWEEN 1 AND 100),
    CONSTRAINT dashboard_widgets_grid_check CHECK (
        x BETWEEN 0 AND 11 AND y BETWEEN 0 AND 199
        AND width BETWEEN 1 AND 12 - x AND height BETWEEN 1 AND 20),
    CONSTRAINT dashboard_widgets_config_check CHECK (jsonb_typeof(configuration) = 'object')
);

CREATE INDEX dashboards_workspace_idx ON dashboards.dashboards (workspace_id, visibility, id);
CREATE INDEX dashboards_owner_idx ON dashboards.dashboards (owner_id, workspace_id);
CREATE INDEX dashboard_widgets_dashboard_idx ON dashboards.dashboard_widgets (dashboard_id, y, x);

CREATE TRIGGER dashboards_set_updated_at
    BEFORE UPDATE ON dashboards.dashboards FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();
CREATE TRIGGER dashboard_widgets_set_updated_at
    BEFORE UPDATE ON dashboards.dashboard_widgets FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- A group dashboard can only name a group of its own workspace.
CREATE FUNCTION dashboards.dashboard_group_workspace() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.group_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM workspaces.groups work_group
        WHERE work_group.id = NEW.group_id AND work_group.workspace_id = NEW.workspace_id
    ) THEN
        RAISE EXCEPTION 'group does not belong to the dashboard workspace'
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER dashboards_group_workspace
    BEFORE INSERT OR UPDATE OF group_id, workspace_id ON dashboards.dashboards
    FOR EACH ROW EXECUTE FUNCTION dashboards.dashboard_group_workspace();

CREATE FUNCTION dashboards.enforce_dashboard_limit() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF (SELECT count(*) FROM dashboards.dashboards
        WHERE owner_id = NEW.owner_id AND workspace_id = NEW.workspace_id) >= 100 THEN
        RAISE EXCEPTION 'a user may own at most 100 dashboards per workspace'
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER dashboards_owner_limit
    BEFORE INSERT OR UPDATE OF owner_id, workspace_id ON dashboards.dashboards
    FOR EACH ROW EXECUTE FUNCTION dashboards.enforce_dashboard_limit();

CREATE FUNCTION dashboards.enforce_widget_limit() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF (SELECT count(*) FROM dashboards.dashboard_widgets
        WHERE dashboard_id = NEW.dashboard_id) >= 50 THEN
        RAISE EXCEPTION 'a dashboard may hold at most 50 widgets'
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER dashboard_widgets_limit
    BEFORE INSERT OR UPDATE OF dashboard_id ON dashboards.dashboard_widgets
    FOR EACH ROW EXECUTE FUNCTION dashboards.enforce_widget_limit();
