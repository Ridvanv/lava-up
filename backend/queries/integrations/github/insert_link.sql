INSERT INTO integrations.task_github_links
(id, task_id, workspace_id, repo_owner, repo_name, ref_type, ref_name, ref_url, external_id, created_by)
VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
ON CONFLICT (task_id, repo_owner, repo_name, ref_type, ref_name)
DO UPDATE SET ref_url = COALESCE(EXCLUDED.ref_url, task_github_links.ref_url),
              external_id = COALESCE(EXCLUDED.external_id, task_github_links.external_id)
RETURNING id, task_id, workspace_id, repo_owner, repo_name, ref_type, ref_name,
          ref_url, external_id, created_by, created_at
