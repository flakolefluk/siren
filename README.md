# Siren — Phase 0 Spike

A minimal Laravel Rust vertical slice for **Siren**, the status page and incident communications product described in [`docs/project-plan.md`](docs/project-plan.md).

This is a **spike**, not the production app. It exists to validate framework behavior, throughput, workflows, and developer velocity.

Planning and Phase 0 material lives in [`docs/`](docs); framework documentation snapshots used during the assessment live in [`research/`](research). Deployment, observability, and backup procedures are in [`docs/operations.md`](docs/operations.md).

## What works

- Public status page: `GET /` for the default team (or `GET /{team}` for an explicit team; snapshot cached for 10 seconds, invalidated on incident changes)
- Health check: `GET /up`
- Framework version: `GET /api/version`
- Typed models: teams, services, incidents, incident updates, subscribers, subscriptions, deliveries
- Incident state machine with explicit transitions
- Console commands to declare and update incidents
- Durable fan-out workflow with idempotent delivery rows
- Durable incident lifecycle workflow with sleeps, postmortem approval, and timeout escalation
- Queued email delivery with retries and backoff
- Public Reverb broadcast + private team channel
- pgvector keyword/semantic/hybrid search over incidents
- Public page sends `ETag` + `Cache-Control` with 304 revalidation
- Session login, memberships, incident policies, login rate limiting
- Bearer-token API guard
- 10k load-test subscriber seeder and bulk delivery creation
- Responder console (Inertia + React), services/groups, incident timeline, postmortems + attachments, audit CSV/retention, feature flags, SMS behind a flag, hybrid search + similar incidents, Inertia live props + public SSE fallback
- 111 passing Rust tests (`cargo test`), status page browser harness, plus frontend typecheck/lint/build checks

## Setup

```bash
# Postgres 17 + pgvector on 5434
docker run -d --name siren-pgvector \
  -e POSTGRES_HOST_AUTH_METHOD=trust \
  -e POSTGRES_DB=siren \
  -p 5434:5432 \
  -v siren-pgvector-data:/var/lib/postgresql/data \
  pgvector/pgvector:pg17

# Optional Redis on 6380 (queue benchmarks / Redis-backed dev)
docker run -d --name siren-redis -p 6380:6379 redis:7-alpine

export PATH="$HOME/.cargo/bin:$HOME/.laravel/bin:$PATH"

laravel migrate
laravel db:seed
npm install
npm run build
laravel dev
```

Open <http://127.0.0.1:8000/>. With multiple teams, `/` serves the first team unless `SIREN_DEFAULT_TEAM=<team-slug>` is set; `/<team>` still serves any team explicitly.

## Drive an incident

```bash
laravel incidents:declare siren "Elevated database latency" --impact major
laravel incidents:update 1 identified "We traced it to a saturated connection pool."
laravel queue:work --queue=notifications,default --stop-when-empty
```

Seed a 10k fan-out:

```bash
laravel spike:seed-subscribers siren --count=10000
laravel incidents:declare siren "Load test incident" --impact major
laravel incidents:update 3 identified "Fan-out to ten thousand subscribers."
laravel queue:work --queue=default --stop-when-empty
laravel queue:work --queue=notifications --stop-when-empty
# add --concurrency=4 or --concurrency=8 for the Redis benchmark
```

`laravel dev` starts a worker that listens to both `notifications` and `default` queues. If you run a worker manually, pass `--queue=notifications,default`.

## Auth

- `GET /login` — login form (`test@example.com` / `password`)
- `POST /login`, `POST /logout`
- `GET /app/incidents/{incident}` — authenticated JSON, team-scoped
- `POST /app/incidents/{incident}/updates` — authenticated JSON update

Policies return `404` across tenant boundaries and `403` for viewers.

Issue a bearer token for the API:

```bash
laravel auth:issue-token test@example.com
curl -H "Authorization: Bearer <token>" http://127.0.0.1:8000/api/incidents/1
```

## Search

```bash
laravel spike:seed-incidents siren --count=10000
laravel search:import Incident
laravel spike:search "database latency"
laravel spike:search "database latency" --semantic
laravel spike:search "database latency" --hybrid
laravel spike:search-relevance --team siren
```

The local embedder is deterministic bag-of-words, not a real model; it validates the pipeline, not relevance quality.
`EMBEDDING_PROVIDER` defaults to `local`; set `EMBEDDING_PROVIDER=opencode-go` with `OPENCODE_API_KEY` to use OpenCode Go's OpenAI-compatible embeddings (`EMBEDDING_BASE_URL`, `EMBEDDING_MODEL` default to `https://opencode.ai/inference/go/openai/v1` and `text-embedding-3-small`, 1536 dims). `tests/search_relevance.rs` runs the hand-labeled fixture in `tests/fixtures/search_relevance.json` (local baseline: keyword 0.55, semantic 0.85, hybrid 0.90 recall@3); `spike:search-relevance` runs the same fixture in a seeded team (and removes its fixture incidents) for live provider evaluation. Live OpenCode Go run (2026-12-23): keyword 0.55, semantic 1.00, hybrid 1.00 recall@3 / MRR.

## Realtime probe

```bash
./target/debug/siren reverb:start
# in another terminal:
REVERB_CHANNEL=status-page.1 node scripts/reverb-probe.mjs
# publish an update from the console or API; the client prints IncidentUpdated
```

Reverb is local-only in dev; production uses Stratus-managed Reverb. Browser live props read `window.__SIREN_REVERB__` injected from the runtime `REVERB_*` env, so works even though Stratus builds do not receive `VITE_REVERB_*` at build time. The public SSE `/events` stream works directly/local, but the Stratus gateway buffers long-lived responses, so the public page falls back to polling `/status-version` every 15 seconds when SSE does not open within 5 seconds (see `docs/07-verification-log.md` loops 6–8). See [`docs/operations.md`](docs/operations.md).

Public status page browser harness:

```bash
# With a seeded local server on 127.0.0.1:8019 (or pass SIREN_BASE_URL):
npm run test:status-browser
```

The harness proxies the real status page from the running server into headless Chrome/Chromium (`CHROME_PATH` overrides the binary), then checks that a fast SSE stream stays on SSE and reloads on an update, a buffered SSE stream falls back to `/status-version` polling after 5 seconds and reloads only on a version change, and an SSE reconnect catches up without polling. Use `SIREN_STATUS_PATH=/siren` to target an explicit team page.

1k connection load probe:

```bash
CONNECTIONS=1000 node scripts/reverb-load.mjs
# subscribed=1000 connected=1000 failed=0
```

## Crash probe

Deterministic idempotency test for a workflow step that performs an external effect:

```bash
SIREN_SPIKE_CRASH_WINDOW_MS=5000 ./target/debug/siren spike:probe kill-test
SIREN_SPIKE_CRASH_WINDOW_MS=5000 ./target/debug/siren queue:work --queue=default
# observe the row in spike_probe_effects, then kill -9 the worker
# wait 60s for the lease, restart the worker, and confirm one effect row
```

The step key is stable across retries (`{run_id}:{step_name}`), so `insert_or_ignore` writes exactly one effect. See `docs/phase-0-checklist.md` for the full run.

## Verify

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

## Layout

- `src/models/` — typed models, enums, factories
- `src/actions/incidents.rs` — declare/update domain actions
- `src/workflows/incident_update_fan_out.rs` — durable fan-out
- `src/workflows/incident_lifecycle.rs` — sleeps, postmortem approval, escalation
- `src/jobs/deliver_notification.rs` — email delivery worker
- `src/http/handlers/status_pages.rs` — public status page
- `resources/views/status_page.html` — Jinja status page
- `src/console/incidents.rs` — CLI commands
- `database/migrations/` — schema + workflow tables
- `tests/` — feature tests

## Looping

Siren is set up for fresh-session loops like Stratus. Read [`AGENTS.md`](AGENTS.md)
(**Working in loops**), [`docs/08-current-state.md`](docs/08-current-state.md),
and [`docs/09-session-performance.md`](docs/09-session-performance.md). Run:

```sh
scripts/ralph.sh --for 1h      # fresh-session loop until the deadline
scripts/ralph.sh -n 3          # or a fixed number of iterations
```

Each loop picks one candidate, ships code + tests + docs, verifies live when
needed, commits, updates the handoff, and stops.

## Caveats

- The public page snapshot is cached for 10 seconds with ETag/304 revalidation; `Last-Modified` is not implemented.
- Email defaults to the `log` mailer; configure Resend/SES for real delivery. `DeliverNotification` sets a stable `Idempotency-Key: delivery:<id>` header, and Siren's Resend transport (`src/services/resend.rs`) sends that as the HTTP idempotency key across retries — mocked-tested and live-verified against Resend (two attempts produced one delivered email).
- SMS defaults to `log`; Telnyx delivery is behind the `sms_notifications` feature flag.
- Sentry error/log forwarding is enabled by setting `SENTRY_DSN` and is a no-op when unset; OTLP tracing is wired via the `opentelemetry` feature.
- Search keeps a deterministic local embedder by default; `EMBEDDING_PROVIDER=opencode-go` uses OpenCode Go `text-embedding-3-small` via `OPENCODE_API_KEY`. The 12-incident/20-query relevance harness runs in tests and via `spike:search-relevance` (live OpenCode Go: keyword 0.55, semantic 1.00, hybrid 1.00 recall@3); real query embeddings add external API latency (~0.6 s/query from local dev).
- `laravel-rust 0.4.0` is beta; pin it and expect breaking changes.

See [`docs/release-notes.md`](docs/release-notes.md) for the v0.1.0 release, [`docs/mvp-checklist.md`](docs/mvp-checklist.md) for MVP status, and [`docs/08-current-state.md`](docs/08-current-state.md) for the next loop candidates and live environment.
