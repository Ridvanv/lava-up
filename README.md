# Lava Up

A project management app: spaces, lists, sprints, a backlog and planning, docs, chat and AI delivery documents.

- `backend/`: Rust API (axum + Postgres)
- `web/`: SvelteKit web app
- `packages/sdk/`: TypeScript SDK and the demo seed
- `desktop/`: Electron shell around the web app

Everything runs in Docker: Postgres, Redis, Mailpit, storage, backend, web and proxy.
Every step works with `pnpm` or `make`; use whichever you prefer.

## Requirements

- Docker with Compose
- Node.js 24+ and pnpm
- make (optional)

## Setup

1. Create your environment file. The defaults work for local development.

   ```bash
   cp .env.example .env
   ```

2. Install the dependencies.

   ```bash
   pnpm install    # or: make install
   ```

3. Start the stack. This waits until every service is healthy.

   ```bash
   pnpm stack:up   # or: make up
   ```

4. Fill the database with demo data.

   ```bash
   pnpm seed       # or: make seed
   ```

5. Open http://localhost:3000 and click **Fill demo credentials** to sign in as the demo admin.

## First admin without the seed

The seed is demo data. To start with an empty database instead (or on a real deployment), invite
the first admin from the command line:

```bash
pnpm admin:create --email you@company.com --name "Your Name"
# or: make admin EMAIL=you@company.com NAME="Your Name"
```

It prints a single-use activation link (valid for 72 hours). Open it and choose a password there,
so no password ever goes through your shell history. The invite email also lands in Mailpit.
The command needs the stack's database, so run `pnpm stack:up` first.

With the production image, run the binary directly, for example
`docker compose --profile release run --rm backend-release create-admin --email … --name "…"`.

## Hidden sprint points

Anyone with `sprints.manage` can click the lock next to the **Sprint points** column header in a
sprint and pick the people who should not see the points. In a space's backlog, the same lock needs
`backlog.manage`. Those people still see the column, but not its values, sums or totals. Only the
person who set the lock can change it or unlock it. The seed locks **WEB Sprint 2** and the
**Acme Product** backlog as the development admin.

## Useful commands

| pnpm | make | What it does |
| --- | --- | --- |
| `pnpm seed:reset` | `make seed-reset` | Wipe the database and seed it again |
| `pnpm admin:create --email … --name "…"` | `make admin EMAIL=… NAME="…"` | Invite an admin without the seed (prints an activation link) |
| `pnpm stack:logs` | `make logs` | Follow the web, backend and proxy logs |
| `pnpm stack:down` | `make down` | Stop the stack (data is kept) |
| `pnpm desktop:dev` | `make electron` | Open the Electron app (`make electron` also starts the stack) |
| | `make web` | Start the stack and open the web app in your browser |
| | `make help` | List every make target |

Emails sent by the app (invites, password resets) appear in Mailpit at http://localhost:8025.
