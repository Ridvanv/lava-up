-- A doc may belong to a folder (a project: lists grouped in a space). Folder docs are space docs placed
-- in the folder, so the space's members see them; a doc is in a folder or in a list, never both.
ALTER TABLE docs.docs ADD COLUMN folder_id uuid;
ALTER TABLE docs.docs
    ADD CONSTRAINT docs_folder_or_group CHECK (folder_id IS NULL OR group_id IS NULL),
    ADD CONSTRAINT docs_folder_fkey FOREIGN KEY (folder_id, workspace_id)
        REFERENCES workspaces.workspace_folders (id, workspace_id);
CREATE INDEX docs_folder_idx ON docs.docs (folder_id) WHERE folder_id IS NOT NULL;
