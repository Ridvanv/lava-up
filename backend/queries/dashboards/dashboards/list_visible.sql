SELECT board.id, board.workspace_id, board.group_id, board.owner_id,
       board.visibility AS "visibility: DashboardVisibility", board.name,
       board.created_at, board.updated_at, board.archived_at
FROM dashboards.dashboards board
WHERE board.workspace_id = $1 AND board.archived_at IS NULL
  AND ($3 OR board.owner_id = $2 OR board.visibility = 'workspace'
       OR (board.visibility = 'group' AND EXISTS (
           SELECT 1 FROM workspaces.group_members member
           WHERE member.group_id = board.group_id AND member.user_id = $2)))
ORDER BY board.created_at DESC, board.id DESC
