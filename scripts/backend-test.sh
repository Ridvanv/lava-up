#!/usr/bin/env bash
# Runs backend tests (or any cargo command) in the backend-test container
# against throwaway Postgres, Redis and S3 services, then removes them.
#
#   scripts/backend-test.sh                      # cargo test --workspace
#   scripts/backend-test.sh cargo test --test push_delivery
#   scripts/backend-test.sh gates                # fmt, clippy, tests, sqlx check, audit
set -euo pipefail
cd "$(dirname "$0")/.."

compose=(docker compose --profile test)
project="$(basename "$PWD")"
cleanup() {
  for service in backend-test postgres-test redis-test storage-test; do
    docker ps -aq --filter "label=com.docker.compose.project=$project" \
      --filter "label=com.docker.compose.service=$service" | xargs -r docker rm --force --volumes >/dev/null 2>&1 || true
  done
}
trap cleanup EXIT
cleanup

if [[ "${1:-}" == "gates" ]]; then
  set -- sh -c 'cargo fmt --all --check \
    && cargo clippy --workspace --all-targets -- -D warnings \
    && cargo test --workspace \
    && sqlx migrate run \
    && cargo sqlx prepare --check --workspace -- --all-targets \
    && cargo audit'
fi

"${compose[@]}" run --rm --build -T backend-test "$@" &
child=$!
trap 'cleanup; kill -TERM "$child" 2>/dev/null; wait "$child" 2>/dev/null; exit 130' INT TERM HUP
wait "$child"
