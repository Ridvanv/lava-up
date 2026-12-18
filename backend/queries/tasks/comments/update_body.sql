UPDATE tasks.task_comments SET body = $2, edited_at = now() WHERE id = $1
