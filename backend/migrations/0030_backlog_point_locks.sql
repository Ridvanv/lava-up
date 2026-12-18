-- The same for a space's backlog (its tasks in no sprint), one lock per space.
CREATE TABLE tasks.backlog_point_locks (
    workspace_id uuid PRIMARY KEY REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    locked_by    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    hidden_from  uuid[] NOT NULL CHECK (cardinality(hidden_from) BETWEEN 1 AND 500),
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now()
);
