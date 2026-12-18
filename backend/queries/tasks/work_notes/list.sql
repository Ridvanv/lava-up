SELECT note.id, note.task_id, note.status_id, note.status_name, status.color AS "status_color?",
       note.author_id, author.display_name AS "author_name?", note.body, note.created_at
FROM tasks.work_notes note
LEFT JOIN workspaces.statuses status ON status.id = note.status_id
LEFT JOIN auth.users author ON author.id = note.author_id
WHERE note.task_id = $1
ORDER BY note.created_at DESC, note.id DESC
LIMIT 200
