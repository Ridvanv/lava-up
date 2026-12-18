WITH generated AS (
    SELECT generate_series(date_trunc($2::text, $3::date::timestamp),
                           date_trunc($2::text, $4::date::timestamp),
                           CASE $2::text
                               WHEN 'day' THEN interval '1 day'
                               WHEN 'week' THEN interval '1 week'
                               ELSE interval '1 month'
                           END)::date AS start
),
scoped AS (
    SELECT task.id, task.position, task.story_points,
           date_trunc($2::text, task.due_date::timestamp)::date AS bucket_start
    FROM tasks.tasks task
    WHERE task.group_id = $1
      AND task.archived_at IS NULL
      AND ($5 OR task.parent_task_id IS NULL)
      AND task.due_date BETWEEN $3 AND $4
      AND ($6::uuid IS NULL OR task.sprint_id = $6)
      AND ($7::uuid IS NULL OR task.epic_id = $7)
      AND ($8::uuid IS NULL OR EXISTS (
          SELECT 1 FROM tasks.task_assignees assignee
          WHERE assignee.task_id = task.id AND assignee.user_id = $8))
      AND ($9::uuid IS NULL OR EXISTS (
          SELECT 1 FROM tasks.task_tags applied
          WHERE applied.task_id = task.id AND applied.tag_id = $9))
      AND ($10::tasks.task_kind IS NULL OR task.kind = $10)
),
counts AS (
    SELECT bucket_start,
           count(*)::bigint AS task_count,
           coalesce(sum(story_points), 0)::bigint AS points
    FROM scoped
    GROUP BY bucket_start
),
page AS (
    SELECT scoped.id, scoped.bucket_start,
           row_number() OVER (PARTITION BY scoped.bucket_start
                              ORDER BY scoped.position, scoped.id) AS rank
    FROM scoped
    WHERE $11::bigint IS NULL
       OR (scoped.position, scoped.id) > ($11, $12::uuid)
)
SELECT generated.start AS "start!",
       coalesce(max(counts.task_count), 0)::bigint AS "task_count!",
       coalesce(max(counts.points), 0)::bigint AS "points!",
       coalesce(jsonb_agg(page.id ORDER BY page.rank)
                FILTER (WHERE page.id IS NOT NULL), '[]'::jsonb)
           AS "task_ids!: Json<Vec<Uuid>>"
FROM generated
LEFT JOIN counts ON counts.bucket_start = generated.start
LEFT JOIN page ON page.bucket_start = generated.start AND page.rank <= $13
GROUP BY generated.start
ORDER BY generated.start
