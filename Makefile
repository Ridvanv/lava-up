# Lava Up: one-command entry points. Every "start" target brings up the WHOLE app
# (Postgres, Redis, Mailpit, storage, backend, web, proxy) in Docker first.
#
#   make web        whole stack, then open http://localhost:3000 in your browser
#   make electron   whole stack, then the Electron desktop app (only the app window opens)
#   make up / down / logs / ps
#   make seed       demo data; make seed-reset wipes the database and seeds again
#   make admin      invite the first admin without the seed (EMAIL=... NAME="...")
#   make check      SDK + web + desktop type checks, lint and unit tests

APP_URL ?= http://localhost:3000

.DEFAULT_GOAL := help
.PHONY: help up down restart logs ps web electron desktop install check lint test backend-test seed seed-reset admin

help: ## Show the available targets
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z_-]+:.*## / {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

install: ## Install workspace dependencies on the host (needed for Electron and checks)
	pnpm install

up: ## Start the whole stack in Docker and wait until every service is healthy
	pnpm stack:up

down: ## Stop the stack (volumes are kept)
	pnpm stack:down

restart: down up ## Restart the whole stack

logs: ## Follow web, backend and proxy logs
	pnpm stack:logs

ps: ## Show the stack's containers and health
	docker compose ps

web: up ## Whole app in the browser: stack up, then open the web app
	@echo "Lava Up is running at $(APP_URL)"
	@open "$(APP_URL)" 2>/dev/null || xdg-open "$(APP_URL)" 2>/dev/null || true

electron: up ## Whole app in Electron: stack up, then the desktop app window
	pnpm desktop:dev

desktop: electron ## Alias for electron

check: ## Type checks, lint and unit tests for SDK, web and desktop
	pnpm sdk:typecheck
	pnpm web:check
	pnpm web:lint
	pnpm web:test
	pnpm desktop:typecheck
	pnpm desktop:test

lint: ## Prettier + ESLint for the web app
	pnpm web:lint

test: ## Unit tests (web + desktop)
	pnpm web:test
	pnpm desktop:test

backend-test: ## Backend tests in their own containers
	scripts/backend-test.sh

seed: ## Seed the development database with demo data
	pnpm seed

seed-reset: ## Wipe the development database and seed it again
	pnpm seed:reset

admin: ## Invite an admin without the seed: make admin EMAIL=you@company.com NAME="Your Name"
	@test -n "$(EMAIL)" -a -n "$(NAME)" || { echo 'usage: make admin EMAIL=you@company.com NAME="Your Name"'; exit 1; }
	pnpm admin:create --email "$(EMAIL)" --name "$(NAME)"
