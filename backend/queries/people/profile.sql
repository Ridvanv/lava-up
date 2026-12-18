-- One person's profile, with counts limited to what the viewer can see ($2: sees everything, $3: viewer).
SELECT person.id AS user_id, person.display_name, person.email, person.role AS "role: Role",
       person.status::text AS "account_status!", person.description, person.time_zone,
       CASE WHEN person.status_expires_at IS NULL OR person.status_expires_at > now() THEN person.status_emoji END AS status_emoji,
       CASE WHEN person.status_expires_at IS NULL OR person.status_expires_at > now() THEN person.status_text END AS status_text,
       CASE WHEN person.status_expires_at IS NULL OR person.status_expires_at > now() THEN person.status_expires_at END AS status_expires_at,
       person.last_seen_at,
       (SELECT count(*) FROM tasks.task_assignees assignee
          JOIN tasks.tasks task ON task.id = assignee.task_id AND task.archived_at IS NULL
          JOIN workspaces.statuses status ON status.id = task.status_id
          JOIN workspaces.groups work_group ON work_group.id = task.group_id AND work_group.archived_at IS NULL
         WHERE assignee.user_id = person.id AND status.category IN ('not_started', 'active')
           AND ($2 OR EXISTS (SELECT 1 FROM workspaces.group_members member
                              WHERE member.group_id = task.group_id AND member.user_id = $3))) AS "open_tasks!",
       (SELECT count(*) FROM tasks.task_comments comment
          JOIN tasks.tasks task ON task.id = comment.task_id AND task.archived_at IS NULL
         WHERE comment.author_id = person.id
           AND ($2 OR EXISTS (SELECT 1 FROM workspaces.group_members member
                              WHERE member.group_id = task.group_id AND member.user_id = $3))) AS "comments!"
FROM auth.users person
WHERE person.id = $1
