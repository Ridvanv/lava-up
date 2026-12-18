-- Team and planning (ClickUp's "Team & Company" space with "Planning V2"): one workspace is the
-- team space, above all other spaces. It holds the company's single planning list, the overview
-- of all work per month, plus team docs. The planning list is an ordinary group (statuses,
-- assignees, time tracking, custom fields all apply), kept out of the list tree and pointed at
-- from the workspace. Everyone belongs to the team space and its planning list.

ALTER TABLE workspaces.workspaces ADD COLUMN is_team boolean NOT NULL DEFAULT false;
-- At most one team space at a time.
CREATE UNIQUE INDEX workspaces_one_team_key ON workspaces.workspaces (is_team)
    WHERE is_team AND archived_at IS NULL;

ALTER TABLE workspaces.workspaces ADD COLUMN planning_group_id uuid;
ALTER TABLE workspaces.workspaces
    ADD CONSTRAINT workspaces_planning_group_fkey FOREIGN KEY (planning_group_id, id)
        REFERENCES workspaces.groups (id, workspace_id);
CREATE UNIQUE INDEX workspaces_planning_group_key ON workspaces.workspaces (planning_group_id)
    WHERE planning_group_id IS NOT NULL;

-- How many minutes a member works per week (Monday to Friday), for the capacity view.
-- 40 hours by default; 0 means not plannable.
ALTER TABLE workspaces.workspace_members
    ADD COLUMN weekly_capacity_minutes integer NOT NULL DEFAULT 2400,
    ADD CONSTRAINT workspace_members_weekly_capacity_range
        CHECK (weekly_capacity_minutes BETWEEN 0 AND 10080);

-- The month a task is planned in (always the first day of that month).
ALTER TABLE tasks.tasks
    ADD COLUMN planned_month date,
    ADD CONSTRAINT tasks_planned_month_first_day
        CHECK (planned_month IS NULL OR extract(day FROM planned_month) = 1);
CREATE INDEX tasks_planned_month_idx ON tasks.tasks (group_id, planned_month)
    WHERE planned_month IS NOT NULL;

-- The sprint a planning task stands for. Every sprint of the other spaces gets one planning task
-- (created with the sprint, or adopted when the team is set up); a planning task without a sprint
-- is still in prep, until "Plan" creates its sprint in a project. Sprints are never deleted.
ALTER TABLE tasks.tasks ADD COLUMN planned_sprint_id uuid REFERENCES tasks.sprints (id);
CREATE UNIQUE INDEX tasks_planned_sprint_key ON tasks.tasks (planned_sprint_id)
    WHERE planned_sprint_id IS NOT NULL;

-- New users join the team space and its planning list, so anyone can be planned.
CREATE FUNCTION workspaces.join_team() RETURNS trigger AS $$
BEGIN
    INSERT INTO workspaces.workspace_members (workspace_id, user_id, added_by)
    SELECT team.id, NEW.id, NULL
    FROM workspaces.workspaces team
    WHERE team.is_team AND team.archived_at IS NULL
    ON CONFLICT DO NOTHING;
    INSERT INTO workspaces.group_members (group_id, workspace_id, user_id, added_by)
    SELECT team.planning_group_id, team.id, NEW.id, NULL
    FROM workspaces.workspaces team
    WHERE team.is_team AND team.archived_at IS NULL AND team.planning_group_id IS NOT NULL
    ON CONFLICT DO NOTHING;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER users_join_team
    AFTER INSERT ON auth.users
    FOR EACH ROW EXECUTE FUNCTION workspaces.join_team();
