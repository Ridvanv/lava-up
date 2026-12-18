WITH query AS (SELECT websearch_to_tsquery('simple', $2) AS terms),
hits AS (
    SELECT 'task'::text AS kind, task.id, task.title,
           (work_group.key || '-' || task.number) AS key, NULL::uuid AS doc_id,
           ts_rank(task.search_vector, query.terms) AS rank
    FROM tasks.tasks task
    JOIN workspaces.groups work_group ON work_group.id = task.group_id
    CROSS JOIN query
    WHERE task.workspace_id = $1
      AND task.archived_at IS NULL
      AND task.search_vector @@ query.terms
      AND tasks.task_is_visible(task.id, $4, $3)
    UNION
    SELECT 'task'::text, task.id, task.title,
           (work_group.key || '-' || task.number), NULL::uuid,
           ts_rank(task.search_vector, query.terms)
    FROM workspaces.groups work_group
    JOIN tasks.tasks task ON task.group_id = work_group.id
    CROSS JOIN query
    WHERE work_group.workspace_id = $1
      AND $7::text IS NOT NULL
      AND work_group.key = $7
      AND task.number = $8
      AND task.archived_at IS NULL
      AND tasks.task_is_visible(task.id, $4, $3)
    UNION
    SELECT 'page'::text, page.id, page.title, NULL::text, page.doc_id,
           ts_rank(page.search_vector, query.terms)
    FROM docs.doc_pages page
    CROSS JOIN query
    WHERE page.workspace_id = $1
      AND page.archived_at IS NULL
      AND page.search_vector @@ query.terms
      AND docs.doc_is_visible(page.doc_id, $4, $3)
),
ranked AS (
    SELECT hits.kind, hits.id, hits.title, hits.key, hits.doc_id,
           (-(hits.rank * 1000000))::bigint AS sort_value
    FROM hits
)
SELECT ranked.kind AS "kind!", ranked.id AS "id!", ranked.title AS "title!",
       ranked.key, ranked.doc_id, ranked.sort_value AS "sort_value!"
FROM ranked
WHERE ($5::bigint IS NULL OR (ranked.sort_value, ranked.id) > ($5::bigint, $6::uuid))
ORDER BY ranked.sort_value, ranked.id
LIMIT $9
