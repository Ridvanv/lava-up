-- AI documents are written in the background (providers take longer than the 30-second request
-- timeout); a run records who asked, for which list, and how it ended.
CREATE TABLE integrations.ai_runs (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    kind          text NOT NULL CHECK (kind IN ('delivery_document')),
    requested_by  uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    workspace_id  uuid NOT NULL REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    group_id      uuid NOT NULL REFERENCES workspaces.groups (id) ON DELETE CASCADE,
    name          text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100),
    scope         text NOT NULL CHECK (char_length(scope) <= 300),
    provider      text NOT NULL,
    model         text NOT NULL,
    task_count    integer NOT NULL CHECK (task_count >= 0),
    status        text NOT NULL DEFAULT 'running' CHECK (status IN ('running', 'succeeded', 'failed')),
    error         text CHECK (char_length(error) <= 500),
    doc_id        uuid REFERENCES docs.docs (id) ON DELETE SET NULL,
    announced     boolean NOT NULL DEFAULT false,
    created_at    timestamptz NOT NULL DEFAULT now(),
    finished_at   timestamptz,
    CONSTRAINT ai_runs_finished CHECK ((status = 'running') = (finished_at IS NULL))
);

CREATE INDEX ai_runs_requester_idx ON integrations.ai_runs (requested_by, id DESC);
