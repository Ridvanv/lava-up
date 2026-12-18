-- Statuses like "Acceptance" or "Test" can ask for a note: whoever moves a task into one writes
-- what they did. The notes form the task's work log, next to its comments and activity.
ALTER TABLE workspaces.statuses ADD COLUMN requires_note boolean NOT NULL DEFAULT false;

CREATE TABLE tasks.work_notes (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    task_id     uuid NOT NULL REFERENCES tasks.tasks (id) ON DELETE CASCADE,
    -- The status the task moved into with this note; kept by name if the status goes away.
    status_id   uuid REFERENCES workspaces.statuses (id) ON DELETE SET NULL,
    status_name text NOT NULL,
    author_id   uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    body        text NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT work_notes_body_length CHECK (char_length(btrim(body)) BETWEEN 1 AND 5000)
);

CREATE INDEX work_notes_task_idx ON tasks.work_notes (task_id, created_at DESC);
