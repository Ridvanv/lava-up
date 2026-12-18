-- A doc may belong to a sprint of its group (sprint notes, retros, plans), next to the group's own docs.
ALTER TABLE docs.docs ADD COLUMN sprint_id uuid;
ALTER TABLE docs.docs
    ADD CONSTRAINT docs_sprint_needs_group CHECK (sprint_id IS NULL OR group_id IS NOT NULL),
    ADD CONSTRAINT docs_sprint_fkey FOREIGN KEY (sprint_id, group_id)
        REFERENCES tasks.sprints (id, group_id);
CREATE INDEX docs_sprint_idx ON docs.docs (sprint_id) WHERE sprint_id IS NOT NULL;
