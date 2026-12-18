UPDATE ops.backup_runs SET status=$2, finished_at=now(), object_name=$3, bytes=$4, error=$5, details=$6 WHERE id=$1
