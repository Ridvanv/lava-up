SELECT time_off.id, time_off.user_id, time_off.start_date, time_off.end_date,
       time_off.kind AS "kind!: TimeOffKind", time_off.note
FROM workspaces.time_off time_off
JOIN auth.users account ON account.id = time_off.user_id AND account.status = 'active'
WHERE time_off.start_date <= $2 AND time_off.end_date >= $1
ORDER BY time_off.start_date, time_off.id
