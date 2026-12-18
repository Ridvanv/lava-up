-- Prep lists: reusable checklists for getting a sprint ready ("Client sprint", "Internal
-- sprint"). A new sprint in the planning starts with the steps of the list picked for it; a
-- project (group) can name the list its sprints start with by default.

CREATE TABLE workspaces.prep_lists (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    name       text NOT NULL,
    -- In order. Each step is 1 to 200 characters (checked by the API).
    steps      text[] NOT NULL DEFAULT '{}',
    created_by uuid REFERENCES auth.users (id),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT prep_lists_name_length CHECK (char_length(btrim(name)) BETWEEN 1 AND 60),
    CONSTRAINT prep_lists_steps_count CHECK (cardinality(steps) <= 30)
);

CREATE UNIQUE INDEX prep_lists_name_key ON workspaces.prep_lists (lower(name));

CREATE TRIGGER prep_lists_set_updated_at
    BEFORE UPDATE ON workspaces.prep_lists
    FOR EACH ROW EXECUTE FUNCTION util.set_updated_at();

-- The default prep list of a project: at most one per project.
CREATE TABLE workspaces.prep_list_projects (
    group_id     uuid PRIMARY KEY REFERENCES workspaces.groups (id) ON DELETE CASCADE,
    prep_list_id uuid NOT NULL REFERENCES workspaces.prep_lists (id) ON DELETE CASCADE
);

CREATE INDEX prep_list_projects_list_idx ON workspaces.prep_list_projects (prep_list_id);

-- The checklist every new sprint got before prep lists existed.
INSERT INTO workspaces.prep_lists (name, steps) VALUES (
    'Standard sprint',
    ARRAY[
        'Scope agreed with the client',
        'Estimate and price approved',
        'Designs ready',
        'Stories written and refined',
        'Team and lead available',
        'Kick-off planned'
    ]
);
