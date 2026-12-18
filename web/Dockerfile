# syntax=docker/dockerfile:1
# Lava Up web app. Build context: the repository root.
#   target dev      → the compose `web` service: Vite with hot reload, source bind-mounted
#   target runtime  → production image (adapter-node), non-root, no toolchain

FROM node:24-alpine AS base
RUN npm install -g pnpm@12.21.0
ENV CI=true PNPM_STORE_DIR=/pnpm/store
WORKDIR /repo

# ---- development ----
FROM base AS dev
COPY web/docker-dev.sh /usr/local/bin/web-dev
RUN chmod +x /usr/local/bin/web-dev
EXPOSE 3000
CMD ["web-dev"]

# ---- production build ----
FROM base AS build
COPY pnpm-lock.yaml pnpm-workspace.yaml package.json ./
COPY packages/sdk/package.json packages/sdk/
COPY web/package.json web/
RUN --mount=type=cache,id=pnpm,target=/pnpm/store pnpm fetch --frozen-lockfile
COPY packages/sdk packages/sdk
COPY web web
RUN --mount=type=cache,id=pnpm,target=/pnpm/store \
    pnpm install --frozen-lockfile --offline --filter 'web...' \
 && pnpm --filter @lavaup/sdk build \
 && pnpm --filter web build

FROM node:24-alpine AS runtime
RUN addgroup -S lavaup && adduser -S -G lavaup -u 10001 lavaup
WORKDIR /app
# Every web dependency is bundled into build/ by adapter-node, so no node_modules are needed.
COPY --from=build --chown=lavaup:lavaup /repo/web/build ./build
COPY --from=build --chown=lavaup:lavaup /repo/web/package.json ./package.json
USER lavaup
ENV NODE_ENV=production PORT=3000
EXPOSE 3000
HEALTHCHECK --interval=10s --timeout=3s --retries=5 CMD wget -qO- http://127.0.0.1:3000/healthz || exit 1
CMD ["node", "build"]
