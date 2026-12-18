SELECT anchor.position AS "lower?",
       (SELECT min(sibling.position) FROM tasks.tasks sibling
        WHERE sibling.group_id = $1
          AND sibling.parent_task_id IS NOT DISTINCT FROM $2
          AND sibling.id <> $3
          AND ($4::uuid IS NULL
               OR (sibling.position, sibling.id) > (anchor.position, anchor.id)))
       AS "upper?"
FROM (SELECT 1) AS always
LEFT JOIN tasks.tasks anchor ON anchor.id = $4
