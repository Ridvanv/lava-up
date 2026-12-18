-- GitHub links and webhook deliveries.

-- ---- Week 23i: GitHub integration ----

CREATE TABLE integrations.task_github_links (
    id           uuid PRIMARY KEY,
    task_id      uuid NOT NULL REFERENCES tasks.tasks (id) ON DELETE CASCADE,
    workspace_id uuid NOT NULL REFERENCES workspaces.workspaces (id) ON DELETE CASCADE,
    repo_owner   text NOT NULL CHECK (char_length(repo_owner) BETWEEN 1 AND 100),
    repo_name    text NOT NULL CHECK (char_length(repo_name) BETWEEN 1 AND 100),
    ref_type     text NOT NULL CHECK (ref_type IN ('branch','pull_request','commit')),
    ref_name     text NOT NULL CHECK (char_length(ref_name) BETWEEN 1 AND 255),
    ref_url      text CHECK (ref_url IS NULL OR char_length(ref_url) <= 2000),
    external_id  text CHECK (external_id IS NULL OR char_length(external_id) <= 255),
    created_by   uuid REFERENCES auth.users (id) ON DELETE SET NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    UNIQUE (task_id, repo_owner, repo_name, ref_type, ref_name)
);
CREATE INDEX task_github_links_task_idx ON integrations.task_github_links (task_id, created_at, id);
CREATE INDEX task_github_links_workspace_idx ON integrations.task_github_links (workspace_id, repo_owner, repo_name, ref_type);

CREATE TABLE integrations.github_webhook_deliveries (
    id           uuid PRIMARY KEY,
    delivery_id  text NOT NULL UNIQUE,
    event        text NOT NULL,
    signature_ok boolean NOT NULL,
    payload      jsonb NOT NULL,
    received_at  timestamptz NOT NULL DEFAULT now(),
    processed_at timestamptz,
    error        text
);
CREATE INDEX github_webhook_deliveries_received_idx ON integrations.github_webhook_deliveries (received_at, id);
