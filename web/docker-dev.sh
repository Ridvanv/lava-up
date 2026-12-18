#!/bin/sh
# Entry point of the compose `web` service (dev target). The repository is bind-mounted at /repo;
# node_modules and .svelte-kit live in Docker volumes, so host (macOS) binaries never mix in.
set -eu
cd /repo
pnpm install --frozen-lockfile --filter 'web...'
pnpm --filter @lavaup/sdk build
exec pnpm --filter web dev --host 0.0.0.0 --port 3000
