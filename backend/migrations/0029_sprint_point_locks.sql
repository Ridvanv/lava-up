-- A sprint's story points can be hidden from chosen people: the column stays, its values do not
-- show for them. Only whoever set the lock can change or remove it; it goes with that person.
CREATE TABLE tasks.sprint_point_locks (
    sprint_id   uuid PRIMARY KEY REFERENCES tasks.sprints (id) ON DELETE CASCADE,
    locked_by   uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    hidden_from uuid[] NOT NULL CHECK (cardinality(hidden_from) BETWEEN 1 AND 500),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);
