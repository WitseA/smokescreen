# Smokescreen

Smokescreen is a webapp for playing minigames with friends — lobbies with shareable codes, up to 10 players, real-time over WebSockets. Planned games: **Secret Hitler**, **Wavelength**, **Impostor**.

> Lie. Bluff. Win.

This repository contains the production boilerplate: homepage, dark noir styling, lobby create/join flow with live roster, Postgres-backed lobby store, and one-command deploy. Individual games are intentionally not implemented yet — the seam is in place but the first game lands in a follow-up pass.

---

`Page 1 / 7 — Overview`

## Tech stack

| Layer        | Choice                                        | Why                                                                 |
| ------------ | --------------------------------------------- | ------------------------------------------------------------------- |
| Backend      | **Rust + Actix-Web + `actix-web-actors`**     | Excellent native WebSocket support. Actor model fits per-lobby state cleanly. |
| Database     | **Postgres 16** (via `sqlx`)                  | Canonical lobby + roster store. Migrations checked at runtime via `sqlx::migrate!`. |
| Frontend     | **SvelteKit** (static adapter, SPA mode)      | Smallest production bundles of any major framework — ideal for mobile PWA. |
| PWA          | `vite-plugin-pwa` (Workbox)                   | Installable on Android/iOS, offline app shell.                      |
| Hosting      | **Fly.io** (Dockerized) + **Neon** Postgres    | Always-on free VM with native WebSocket support. Neon free tier gives 3 GB Postgres, no sleep. |
| Auth         | _none_ — nickname per lobby                   | Jackbox-style: zero friction. No user table.                        |

---

`Page 2 / 7 — Layout`

## Project layout

```
smokescreen/
├── server/                       # Rust + Actix backend (Shuttle entrypoint)
│   ├── Cargo.toml
│   ├── Shuttle.toml
│   ├── migrations/
│   │   └── 0001_init.sql
│   └── src/
│       ├── main.rs               # #[shuttle_runtime::main] wires pool + LobbyManager + routes
│       ├── error.rs              # AppError + ResponseError
│       ├── games/mod.rs          # GameType enum (seam for future game logic)
│       ├── db/lobby_repo.rs      # sqlx queries
│       ├── lobby/                # Lobby + LobbyManager actors + code gen
│       │   ├── actor.rs
│       │   ├── manager.rs
│       │   └── code.rs
│       └── routes/               # POST /api/lobby, GET /api/lobby/{code}, WS /ws/{code}
│           ├── lobby.rs
│           └── ws.rs
│
├── web/                          # SvelteKit PWA frontend
│   ├── package.json
│   ├── svelte.config.js
│   ├── vite.config.ts            # PWA manifest, dev proxy to :8000
│   ├── static/                   # favicon + (your) icon-192.png, icon-512.png
│   └── src/
│       ├── app.html · app.css · app.d.ts
│       ├── lib/
│       │   ├── api.ts            # typed fetch wrapper
│       │   ├── ws.ts             # LobbyClient (WebSocket)
│       │   ├── storage.ts        # nickname persistence
│       │   └── components/       # SmokeBackground · Button · CodeInput · GameCard
│       └── routes/
│           ├── +layout.{svelte,ts}
│           ├── +page.svelte                  # HOMEPAGE
│           ├── lobby/new/+page.svelte        # create flow
│           └── lobby/[code]/+page.svelte     # lobby room (WS + roster)
│
└── README.md
```

The Actix server serves `/api/*` and `/ws/*` plus the SvelteKit static build from `web/build/` — **one deploy, no CORS**.

---

`Page 3 / 7 — Local development`

## Local development

### Prerequisites

- **Rust** stable (1.75+ recommended) — `rustup default stable`
- **Node.js** 20 LTS — `node -v` should report `v20.x` or newer
- **Postgres** — either a local Docker container (`docker run --rm -e POSTGRES_PASSWORD=pass -p 5432:5432 postgres:16`) or a free Neon database (https://neon.tech)
- **`flyctl`** for deploys — `iwr https://fly.io/install.ps1 -useb | iex` on Windows, or see https://fly.io/docs/flyctl/install/

### One-time setup

```bash
# Backend
cd server
cargo fetch

# Frontend
cd ../web
npm install
```

### Run both processes (two terminals)

Terminal A — backend on `http://localhost:8000`:

```bash
cd server
copy .env.example .env       # then edit DATABASE_URL to point at your Postgres
cargo run
```

The server reads `DATABASE_URL` from `.env`, applies `migrations/*.sql` via `sqlx::migrate!` on boot, and listens on `PORT` (default 8000).

Terminal B — frontend on `http://localhost:5173` (with hot reload):

```bash
cd web
npm run dev
```

Vite proxies `/api` and `/ws` to `:8000`, so the SvelteKit dev server and the Rust server feel like one origin during development.

Open `http://localhost:5173`. Create a lobby. Open the resulting URL in a second browser to verify the live roster broadcasts.

---

`Page 4 / 7 — Database`

## Database

Schema lives in `server/migrations/`. Files are numeric-prefixed and applied in order by `sqlx::migrate!` on every startup.

`0001_init.sql`:

| Table           | Purpose                                                          |
| --------------- | ---------------------------------------------------------------- |
| `lobbies`       | One row per lobby code. Holds `game_type`, `host_nickname`, `status`, `max_players`. |
| `lobby_players` | (lobby_id, nickname) composite PK. Roster.                       |

Adding a migration:

1. Create `server/migrations/0002_<name>.sql`.
2. Restart `cargo shuttle run` (or redeploy) — it runs on boot.
3. For destructive changes write a paired down-migration manually and keep both alongside in the repo until applied in production.

**Lobby state is split intentionally:**
- Postgres = canonical record (survives restarts, lets clients refresh and reconnect).
- Actix `Lobby` actor (in-memory) = live WebSocket sessions + future game state. One actor per active code, spawned lazily by `LobbyManager`.

No user/account table — nicknames are scoped to a single lobby (`(lobby_id, nickname)` is unique).

---

`Page 5 / 7 — Deployment`

## Deployment (Fly.io + Neon)

The whole stack ships as **one container** built by the repo-root `Dockerfile`. The image bundles the Rust binary, migrations, and the SvelteKit static build — Actix serves all of them.

### One-time setup

```bash
# 1. Provision Postgres on Neon
#    Go to https://neon.tech, create a project, copy the POOLED connection string
#    (the one whose host ends in `-pooler.<region>.aws.neon.tech`).

# 2. Install flyctl and authenticate
fly auth signup        # or `fly auth login`

# 3. Claim the app on Fly. This rewrites fly.toml — restore from git afterwards.
fly launch --no-deploy --copy-config --name smokescreen --region ams

# 4. Set the DATABASE_URL secret (NEVER commit this)
fly secrets set DATABASE_URL="postgres://...neon.tech/...?sslmode=require"
```

### Every deploy

```bash
fly deploy
```

That's it — Fly builds the Dockerfile remotely (or locally if Docker is running), pushes the image, runs migrations on boot, and your app is live at `https://smokescreen.fly.dev`.

### Logs and inspection

```bash
fly logs            # follow production logs
fly status          # machine + region state
fly ssh console     # shell into the running machine
fly secrets list    # see which secrets are set (values redacted)
```

### Limits to be aware of

Fly's hobby tier gives ~3 small VMs free; Neon free is 3 GB storage / always-on. A credit card is required for verification on Fly but won't be charged within hobby limits. For the boilerplate's traffic profile (lobby chatter only), expect $0/month.

`min_machines_running = 0` in `fly.toml` lets the VM stop when idle — cheaper but adds a small cold-start. Once you have real players, flip it to `1` for instant joins.

---

`Page 6 / 7 — PWA install`

## Installing as a PWA

The frontend ships a Web App Manifest and a Workbox service worker (via `vite-plugin-pwa`), so the deployed site is installable as a standalone app.

**Android (Chrome / Edge):** open the site → tap `⋮` → _Install app_. The icon lands on the home screen and launches without browser chrome.

**iOS (Safari only):** open the site → tap the share icon → _Add to Home Screen_. iOS does not support installable PWAs from other browsers.

### Replacing placeholder icons

`web/static/` currently has no `icon-192.png` or `icon-512.png`. Drop yours in:

- `web/static/icon-192.png` (192×192)
- `web/static/icon-512.png` (512×512, also used as maskable)
- `web/static/favicon.ico`

Theme/background color (`#0a0a0b`) is set in `vite.config.ts` and `src/app.html` — change in both if you re-theme.

---

`Page 7 / 7 — Roadmap & troubleshooting`

## Roadmap

This boilerplate stops at "lobby works, no games yet." Order for follow-up passes:

1. **Reconnection identity** — session token cookie + `lobby_players.session_token` column so a refresh rejoins the same seat.
2. **Lobby cleanup** — sweep `waiting` lobbies older than ~1h (background tokio task or `pg_cron`).
3. **`Game` trait** — `apply_action`, `state_for_player`, etc. Designed alongside the first concrete game (probably Impostor — simplest rules, exercises the WS broadcast surface).
4. **Games**: Impostor → Wavelength → Secret Hitler (in roughly increasing rule complexity).
5. **Spectator mode** and **late-join** rules per game.

## Troubleshooting

| Symptom                                            | Fix                                                                            |
| -------------------------------------------------- | ------------------------------------------------------------------------------ |
| `cargo run` panics with "DATABASE_URL not set"     | Copy `server/.env.example` to `server/.env` and fill in a Postgres URL.        |
| `error: linker 'link.exe' not found` on Windows    | Install Visual Studio Build Tools 2022 with the "Desktop development with C++" workload. |
| Frontend 502s in dev                               | Make sure the backend on `:8000` is up _before_ `npm run dev`, or just refresh once it is. |
| WebSocket fails with 1006 right after connect      | Check the server logs — usually `LobbyFull` or `NicknameTaken` (returned before the upgrade completes). |
| `fly deploy` builds forever / runs out of memory   | Add `--remote-only` so the build runs on Fly's builders, not your laptop.       |
| Migrations skipped on deploy                       | Confirm the SQL file is in `server/migrations/` and numbered higher than the last applied. |
| Service worker serves stale assets after deploy    | `registerType: 'autoUpdate'` clears it on next page load; force with hard refresh. |

---

`Page 7 / 7 — end`
