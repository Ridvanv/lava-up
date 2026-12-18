-- Teams: named groups of people across the whole company ("Frontend", "Design"). A team can be
-- added to a list (group); everyone in the team then belongs to the list, and stays linked: people
-- who join or leave the team later join or leave the list with it.
--
-- Access keeps living in `group_members` (every task, sprint and assignment check reads it), so a
-- linked team is materialized there. `direct` tells people added one by one from those who are
-- only in through a team; the triggers below keep the team-made rows in step.

CREATE TABLE workspaces.teams (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    name        text NOT NULL,
    -- Lowercase `#rrggbb`.
    color       text NOT NULL DEFAULT '#7b68ee',
    description text,
    created_by  uuid REFERENCES auth.users (id),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT teams_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 60),
    CONSTRAINT teams_color_format CHECK (color ~ '^#[0-9a-f]{6}$'),
    CONSTRAINT teams_description_length CHECK (char_length(description) <= 500)
);

CREATE UNIQUE INDEX teams_name_key ON workspaces.teams (lower(name));

CREATE TRIGGER teams_set_updated_at
    BEFORE UPDATE ON workspaces.teams
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

CREATE TABLE workspaces.team_members (
    team_id  uuid NOT NULL REFERENCES workspaces.teams (id) ON DELETE CASCADE,
    user_id  uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    added_by uuid REFERENCES auth.users (id),
    added_at timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (team_id, user_id)
);

CREATE INDEX team_members_user_idx ON workspaces.team_members (user_id, team_id);

-- Teams added to a list.
CREATE TABLE workspaces.group_teams (
    group_id     uuid NOT NULL,
    workspace_id uuid NOT NULL,
    team_id      uuid NOT NULL REFERENCES workspaces.teams (id) ON DELETE CASCADE,
    added_by     uuid REFERENCES auth.users (id),
    added_at     timestamptz NOT NULL DEFAULT now(),

    PRIMARY KEY (group_id, team_id),
    CONSTRAINT group_teams_group_fkey FOREIGN KEY (group_id, workspace_id)
        REFERENCES workspaces.groups (id, workspace_id) ON DELETE CASCADE
);

CREATE INDEX group_teams_team_idx ON workspaces.group_teams (team_id, group_id);

-- Added one by one (`true`), or only in through a linked team (`false`).
ALTER TABLE workspaces.group_members ADD COLUMN direct boolean NOT NULL DEFAULT true;

-- Brings one person's team-made membership of one list in line with the teams linked to it: in
-- when a linked team holds them (and they are an active member of the list's space), out when no
-- linked team does and nobody added them directly.
CREATE FUNCTION workspaces.sync_team_access(p_group_id uuid, p_user_id uuid) RETURNS void AS $$
BEGIN
    IF EXISTS (
        SELECT 1
        FROM workspaces.group_teams link
        JOIN workspaces.team_members member ON member.team_id = link.team_id
        WHERE link.group_id = p_group_id AND member.user_id = p_user_id
    ) THEN
        INSERT INTO workspaces.group_members (group_id, workspace_id, user_id, added_by, direct)
        SELECT grp.id, grp.workspace_id, p_user_id, NULL, false
        FROM workspaces.groups grp
        JOIN workspaces.workspace_members space_member
            ON space_member.workspace_id = grp.workspace_id AND space_member.user_id = p_user_id
        JOIN auth.users account ON account.id = p_user_id AND account.status <> 'deactivated'
        WHERE grp.id = p_group_id
        ON CONFLICT (group_id, user_id) DO NOTHING;
    ELSE
        DELETE FROM workspaces.group_members
        WHERE group_id = p_group_id AND user_id = p_user_id AND NOT direct;
    END IF;
END;
$$ LANGUAGE plpgsql;

-- A team added to or taken off a list: sync each of its people.
CREATE FUNCTION workspaces.group_teams_sync() RETURNS trigger AS $$
DECLARE
    link workspaces.group_teams;
    person uuid;
BEGIN
    link := CASE WHEN TG_OP = 'DELETE' THEN OLD ELSE NEW END;
    FOR person IN SELECT user_id FROM workspaces.team_members WHERE team_id = link.team_id LOOP
        PERFORM workspaces.sync_team_access(link.group_id, person);
    END LOOP;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER group_teams_sync
    AFTER INSERT OR DELETE ON workspaces.group_teams
    FOR EACH ROW EXECUTE FUNCTION workspaces.group_teams_sync();

-- Someone joins or leaves a team: sync them on every list the team is on.
CREATE FUNCTION workspaces.team_members_sync() RETURNS trigger AS $$
DECLARE
    membership workspaces.team_members;
    list uuid;
BEGIN
    membership := CASE WHEN TG_OP = 'DELETE' THEN OLD ELSE NEW END;
    FOR list IN SELECT group_id FROM workspaces.group_teams WHERE team_id = membership.team_id LOOP
        PERFORM workspaces.sync_team_access(list, membership.user_id);
    END LOOP;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER team_members_sync
    AFTER INSERT OR DELETE ON workspaces.team_members
    FOR EACH ROW EXECUTE FUNCTION workspaces.team_members_sync();

-- Someone joins a space: they join its lists that one of their teams is on. (Leaving a space
-- already removes them from its lists through the foreign key.)
CREATE FUNCTION workspaces.workspace_members_team_sync() RETURNS trigger AS $$
DECLARE
    list uuid;
BEGIN
    FOR list IN
        SELECT DISTINCT link.group_id
        FROM workspaces.group_teams link
        JOIN workspaces.team_members member ON member.team_id = link.team_id
        WHERE link.workspace_id = NEW.workspace_id AND member.user_id = NEW.user_id
    LOOP
        PERFORM workspaces.sync_team_access(list, NEW.user_id);
    END LOOP;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER workspace_members_team_sync
    AFTER INSERT ON workspaces.workspace_members
    FOR EACH ROW EXECUTE FUNCTION workspaces.workspace_members_team_sync();
