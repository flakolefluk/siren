# Phase 0 — Executable Checklist

> **Historical snapshot:** this records the original Phase 0 spike. Many
> unchecked items below were completed during MVP work; use
> [`mvp-checklist.md`](mvp-checklist.md) and
> [`08-current-state.md`](08-current-state.md) for current status.
>
> **Spike location:** [repository root](../)
> **Framework:** `laravel-rust 0.4.0`
> **Toolchain:** Rust 1.100.1, Laravel CLI 0.3.0, Node 26.12.1
> **Status:** Vertical slice working; load/realtime/search/cloud/upgrade experiments remain

This checklist turns [`phase-0-spike.md`](phase-0-spike.md) into concrete, runnable work. Check items off as evidence lands in the Fit Report.

---

## 0. Environment

- [x] Rust installed (`rustc 1.100.1`)
- [x] Laravel CLI installed (`0.3.0`)
- [x] Node/npm available (`26.12.1` / `11.20.0`)
- [x] Postgres 17 + pgvector running locally on `127.0.0.1:5434` (container `siren-pgvector`, database `siren`)
- [x] App scaffolded with `laravel new siren --rust`
- [x] Migrations run (`users`, `sessions`, `cache`, `jobs`, Siren tables, workflow tables)
- [x] Seeder is idempotent (`laravel db:seed` twice succeeds)
- [x] Frontend assets built (`npm run build`)

> The scaffold's shared Cargo cache lives at `~/.cargo/build/laravel-rust`, so `target/` stays small.

---

## 1. Completed vertical slice

- [x] Typed models: `Team`, `Service`, `Incident`, `IncidentUpdate`, `Subscriber`, `Subscription`, `Delivery`
- [x] Typed enums: `ServiceStatus`, `IncidentStatus`, `Impact`, `Channel`, `DeliveryStatus`
- [x] Explicit incident state machine (`can_transition_to`)
- [x] Public status page at `/{team-slug}` using a Jinja view
- [x] Public page snapshot cached for 10 seconds with invalidation on incident changes
- [x] Public page sends `Cache-Control: public, max-age=10, s-maxage=10, stale-while-revalidate=60` and an `ETag` with `304` revalidation
- [x] Public page lists services, active incidents, and recent resolved history
- [x] Branding: accent color, logo URL, and support URL on the public page
- [x] Public incident detail page with a public-only update timeline
- [x] Atom feed of active and past incidents
- [x] Internal notes excluded from public page, detail, and feed
- [x] Append-only audit events for incident declaration and updates
- [x] Responder console (Inertia) for incident list, declaration, publishing, and audit trail
- [x] Public subscribe form with double opt-in and signed unsubscribe links
- [x] 48-hour subscriber verification workflow with expiry cleanup
- [x] Delivery log in the responder console
- [x] Console commands: `incidents:declare`, `incidents:update`
- [x] Durable fan-out workflow (`incidents.update-fanout`)
- [x] Durable incident lifecycle workflow (`incidents.lifecycle`) with 30-minute and 24-hour sleeps
- [x] Postmortem approval wait with typed token, 7-day timeout, and escalation
- [x] Duplicate start protection and duplicate resume no-op
- [x] Idempotent delivery creation (`incident-update:{id}:subscription:{id}`) with chunked bulk inserts
- [x] Queued delivery job with retries/backoff on the `notifications` queue
- [x] Provider idempotency header on every delivery (`Idempotency-Key: delivery:{id}`)
- [x] Email delivery through the `log` mailer (Resend-ready)
- [x] Subscriber verification check before sending
- [x] Tenant-scoped fan-out (a subscriber only receives their team's updates)
- [x] Public `status-page.{team_id}` broadcast on every incident update
- [x] Private `team.{team}.incidents` channel with membership authorization
- [x] Local Reverb server + WebSocket client verified end-to-end
- [x] 1,000 concurrent Reverb subscribers (0 failures)
- [x] pgvector search: keyword, semantic, and hybrid over 10k incidents
- [x] Session login/logout with per-email/IP rate limiting
- [x] Membership authorization plus bearer-token API guard
- [x] Authenticated incident JSON routes with cross-tenant 404 and viewer 403 tests
- [x] 10k load-test subscriber seeder (`spike:seed-subscribers`)
- [x] Tests: 94 passing (`cargo test`)

### Evidence

```text
cargo test                       31 passed
npm run types:check              passed
npm run check                    passed (12 files formatted, 5 files linted)
cargo fmt --check                passed
cargo clippy --all-targets       passed
```

End-to-end run:

```text
laravel incidents:declare siren "Elevated database latency" --impact major
# Declared incident #1: Elevated database latency

laravel incidents:update 1 identified "We traced the latency to a saturated connection pool..."
# Published update #1

laravel queue:work --queue=notifications,default --stop-when-empty
# workflow incidents.update-fanout  30.1ms
# prepared incident update deliveries update_id=1 deliveries=3
# Mail logged to oncall@example.com, support@example.com, customer@example.com
# deliveries: 3 rows, all status=sent
```

Public page after the update:

```text
GET / -> 200
Elevated database latency
identified · major impact · started 2026-12-02T00:25:45.942539Z
```

Lifecycle run:

```text
laravel incidents:declare siren "Lifecycle probe" --impact minor
laravel queue:work --queue=notifications,default --stop-when-empty
# workflow incidents.lifecycle  23.3ms
# step "alert responders" completed, tries=1
# run status=waiting, wake_at=+30m

# After making the sleep due and running workflow:recover:
# step "request update" completed, tries=1
# step "alert responders" still tries=1 (not replayed)
# run sleeping for the 24h postmortem grace period
```

10k fan-out, database queue:

```text
laravel spike:seed-subscribers siren --count=10000
# Team `siren` has 10000 load-test subscribers and 10003 subscriptions (3.65s)

laravel incidents:declare siren "Load test incident" --impact major
laravel incidents:update 3 identified "Fan-out to ten thousand subscribers."
laravel queue:work --queue=default --stop-when-empty
# prepared incident update deliveries update_id=2 deliveries=10003
# workflow incidents.update-fanout  736.0ms

laravel queue:work --queue=notifications --stop-when-empty
# 10,003 deliveries sent
# real 91.09s
# failed_jobs: 0
```

10k fan-out, Redis queue (`QUEUE_CONNECTION=redis`, Redis DB 5):

```text
# prepared incident update deliveries update_id=3 deliveries=10003
# workflow incidents.update-fanout  642.5ms
# real 58.33s to send 10,003 deliveries (concurrency 1)
# failed_jobs: 0
```

Redis worker concurrency:

```text
# concurrency 4: real 9.22s  (~1,086 deliveries/s), 10,003 sent, 0 failed
# concurrency 8: real 7.90s  (~1,266 deliveries/s), 10,003 sent, 0 failed
```

Deterministic kill-9 idempotency probe:

```text
SIREN_SPIKE_CRASH_WINDOW_MS=5000 ./target/debug/siren spike:probe kill-test
# run 01a23475-... started

# worker picks up the step, inserts the effect row, then holds the step open for 5s
# operator sends SIGKILL after observing the effect row
# jobs.attempts=1, reserved_at set, workflow run status=running

# after the 60s lease expires, restart the worker:
SIREN_SPIKE_CRASH_WINDOW_MS=5000 ./target/debug/siren queue:work --queue=default --stop-when-empty
# workflow spike.probe  5.02s
# workflow run status=completed

# effect rows for label `kill-test`: 1
# idempotency key: 01a23475-0c1e-7e2d-b637-0613f3314e6d:record external effect
```

Reverb end-to-end:

```text
./target/debug/siren reverb:start
# Reverb running at `ws://0.0.0.0:8080`

REVERB_CHANNEL=status-page.2 node scripts/reverb-probe.mjs
# connected
# subscribed status-page.2
# EVENT IncidentUpdated status-page.2
# {"team_id":2,"incident_id":7,"title":"Realtime probe","status":"identified","impact":"minor"}

CONNECTIONS=1000 node scripts/reverb-load.mjs
# subscribed=1000 connected=1000 failed=0
# real 1.39s
# Reverb RSS: 10,320 KB -> 35,744 KB
```

Search (10,000 incidents, pgvector, local deterministic embedder):

```text
laravel spike:seed-incidents siren --count=10000
# 10,000 incidents (5.26s)

laravel search:import Incident
# 10,000 `Incident` rows embedded (53.47s)

laravel spike:search "database latency"
# 10 results in 94.6ms

laravel spike:search "database latency" --semantic
# 10 results in 23.5ms

laravel spike:search "database latency" --hybrid
# 10 results in 156.4ms
```

Auth and authorization:

```text
GET  /login                                 200
POST /login                                 302 -> /
GET  /app/incidents/1                       200 as team owner
GET  /app/incidents/1                       404 for another team's user
POST /app/incidents/1/updates               403 for a viewer
GET  /app/incidents/1                       302 -> /login for a guest
POST /login (wrong password)                302 back with email error
POST /login (6th failed attempt)            429 Too Many Requests
GET  /api/incidents/1 (Bearer token)        200
GET  /api/incidents/1 (no/bad token)        401
GET  /api/incidents/1 (other team token)    404
```

---

## 2. Experiment status

| # | Experiment | Status | Evidence / next step |
| --- | --- | --- | --- |
| E1 | Build and iteration speed | **Partial** | Incremental dev build `0.23s`; release build `2m09s`; release binary `62 MB`; disk after release build `4.1 GB free` |
| E2 | Public page throughput | **Partial** | Local `ab` after snapshot caching: 5,000 requests, 50 concurrent, **3,006 req/s**, p95 **23 ms**, p99 **27 ms**, 0 failures; RSS ~56 MB. Also 10,000 requests at 100 concurrent: 2,780 req/s, p95 66 ms. Needs Laravel Cloud 1k/5k sustained run and ETag |
| E3 | Workflow crash semantics | **Done locally** | Lifecycle sleeps/waits; 5 tests prove no step replay across advances, duplicate start returns existing, duplicate resume is `NotFound`, 7-day timeout escalates; delivery job is idempotent on retry and sends `Idempotency-Key: delivery:{id}`. Deterministic kill-9 probe: effect row written, worker SIGKILLed, 60s lease expired, workflow resumed and completed with **one** effect row and key `{run_id}:record external effect`. Still need a provider-level duplicate check against Resend |
| E4 | 10k fan-out | **Done locally** | 10,003 deliveries, 0 failures. Database queue: prepare+enqueue **736 ms**, send **91.09 s** (~110/s). Redis: **642 ms**, send **58.33 s** at concurrency 1 (~172/s), **9.22 s** at concurrency 4 (~1,086/s), **7.90 s** at concurrency 8 (~1,266/s). Still need SQS/Cloud and per-delivery p95 |
| E5 | Realtime | **Done locally + Stratus preview** | `reverb` feature + local server; public `status-page.{team_id}` and private `team.{team}.incidents` channels; broadcast test + real WebSocket client received `IncidentUpdated`; **1,000 concurrent subscribers in 1.39s**, 0 failures, Reverb RSS 10 MB → 36 MB. Loop 5/6: Inertia live prop with reconnect refresh on managed Reverb; runtime `window.__SIREN_REVERB__` from `REVERB_*` env (Stratus Vite build had `key: void 0`); preview Reverb connect 696ms, subscribe 942ms. Stratus preview deploy kept the managed Reverb connection up; SSE `/events` is buffered by the Stratus gateway (0 bytes/17s) while local direct SSE works (~4s poll vs ~0.75s Reverb) |
| E6 | Search | **Done locally** | pgvector + HNSW on `incidents.embedding`; keyword/semantic/hybrid over 10,000 incidents: **94.6 ms / 23.5 ms / 156.4 ms**; tenant-scoped filter test passes; import 10k in 53.47s. Uses a deterministic local bag-of-words embedder, so relevance quality is not validated yet |
| E7 | Deploy/observe | **Not started** | Needs Laravel Cloud preview env, `/up`, OTLP, scale-to-zero |
| E8 | Upgrade cost | **Done** | Upgraded `0.1.4` → `0.2.0` (`migrations!`) and `0.2.0` → `0.4.0` (`Transaction`, `RequestGuard` `&mut Request`); all 93 tests and clippy green |
| E9 | Tenant isolation | **Done locally** | Memberships + session login + async `IncidentPolicy`; bearer-token API guard; tests cover owner update, viewer 403, cross-tenant 404, guest redirect, valid login, invalid credentials, login 429, API 401/200/404. Email verification and password reset flows are built |
| E10 | Agent delivery | **Partial** | The slice was built with the installed skills; measure a fresh agent PR next |

---

## 3. Run it locally

```bash
# Postgres 17 + pgvector on 5434
docker run -d --name siren-pgvector \
  -e POSTGRES_HOST_AUTH_METHOD=trust \
  -e POSTGRES_DB=siren \
  -p 5434:5432 \
  -v siren-pgvector-data:/var/lib/postgresql/data \
  pgvector/pgvector:pg17

# Redis for the queue comparison
docker run -d --name siren-redis -p 6380:6379 redis:7-alpine

export PATH="$HOME/.cargo/bin:$HOME/.laravel/bin:$PATH"
cd siren

laravel migrate
laravel db:seed
npm run build

# 10k load-test subscribers
laravel spike:seed-subscribers siren --count=10000

# Web + queue + Vite
laravel dev
# or, for the release binary:
./target/release/siren
```

Open:

- `http://127.0.0.1:8000/` — public status page
- `http://127.0.0.1:8000/up` — health check
- `http://127.0.0.1:8000/api/version` — framework version

Drive an incident:

```bash
laravel incidents:declare siren "Elevated database latency" --impact major
laravel incidents:update 1 identified "We traced it to a saturated connection pool."
laravel queue:work --queue=notifications,default --stop-when-empty
```

> `laravel dev` starts the queue worker through `npm run dev:queue`, which listens to both `notifications` and `default`. If you run a worker manually, include both queues: `laravel queue:work --queue=notifications,default`.

---

## 4. Remaining work, in order

### E2 — Cloud throughput

- [x] Add an `ETag` header derived from the snapshot version.
- [x] Handle `If-None-Match` with a `304 Not Modified` response.
- [ ] Run `ab`/k6 at 50, 1k, and 5k req/s for 5–10 minutes on Laravel Cloud.
- [ ] Record p50/p95/p99, RSS, CPU, cache hit rate, wake time.
- [ ] Compare against a minimal Laravel PHP page on the same plan.

### E3 — Workflow crash semantics

- [x] Add a workflow with an external effect and a deliberate crash window.
- [x] Kill the worker with `SIGKILL` after the effect but before the step checkpoint.
- [x] Restart after the 60s lease and assert the effect exists exactly once.
- [x] Verify the idempotency key is stable (`{run_id}:{step_name}`).
- [x] Duplicate `start().unique(...)` and duplicate `workflow::resume`.
- [ ] Repeat the kill/restart loop 100 times.
- [ ] Verify provider-level idempotency against Resend using the delivery header.

### E4 — 10k fan-out

- [x] Seed 10,000 subscribers/subscriptions.
- [x] Run with `database` and `redis` (port 6380) queues.
- [ ] Run with SQS/Cloud queues.
- [x] Measure enqueue time, send time, duplicates, failure count.
- [x] Tune worker concurrency 1/4/8 and measure total send time.
- [ ] Instrument per-delivery p95 latency.

### E5 — Realtime

- [x] Enable `reverb` Cargo feature; configure `REVERB_*`; run `laravel reverb:start`.
- [x] Add a public channel for status page updates.
- [x] Add a private channel for the responder console with membership authorization.
- [x] Verify a real WebSocket client receives `IncidentUpdated`.
- [x] Test 1,000 concurrent connections; measure connection time and memory.
- [x] Test reconnect after deploy (managed Reverb connection stayed up across preview deployment 33; local SSE reconnect catch-up in tests).
- [x] Wire a live prop into the Inertia console (runtime Reverb config from `window.__SIREN_REVERB__`; Inertia 3.11 refreshes live props on reconnect).
- [x] Compare SSE (`EventStream`) with Reverb (local: Reverb push ~0.75s vs SSE ~4s poll; Stratus preview: Reverb connect 696ms/subscribe 942ms, SSE buffered by gateway 0 bytes/17s).

### E6 — Search

- [x] Enable `search` feature; add `embedding(1536)` to incidents.
- [x] Enable pgvector; add vector column + HNSW index.
- [x] Seed 10k incidents; `laravel search:import Incident`.
- [x] Measure keyword, semantic, and hybrid latency.
- [x] Verify no cross-tenant results.
- [ ] Hand-label 20 queries and evaluate real relevance.
- [ ] Replace the deterministic local embedder with a real provider.
- [ ] Test 100k incidents and index build time.

### E7 — Deploy/observe

- [ ] Laravel Cloud build: `cargo build --release`, `npm ci && npm run build`.
- [ ] Deploy: `siren migrate --force`.
- [ ] Enable worker + scheduler + managed Reverb/SQS.
- [ ] Configure OTLP/Sentry; verify HTTP → SQL → job → workflow traces.
- [ ] Test scale-to-zero wake and roll-forward deploy.

### E8 — Upgrade

- [ ] Wait for `0.1.5+`; upgrade in a branch.
- [ ] Measure compile errors, behavior changes, test failures, docs accuracy.
- [x] Add `tests/framework_contract.rs` for routes/models/policies/workflows/Inertia.

### E9 — Auth and isolation

- [x] Add a `Membership` model with owner/admin/responder/viewer roles.
- [x] Add session login/logout pages and handlers.
- [x] Add `IncidentPolicy` with `view` and `update` abilities.
- [x] Add authenticated incident JSON routes.
- [x] Add cross-tenant HTTP tests (404, not 403).
- [x] Add bearer-token API guard and token issuance command.
- [x] Rate-limit login attempts.
- [ ] Add email verification and password reset UI.
- [ ] Add status page and postmortem policies.

### E10 — Agent delivery

- [ ] Give a fresh agent `AGENTS.md`, the seven skills, and the bundled docs.
- [ ] Ask for one CRUD resource with policy, validation, Inertia page, and tests.
- [ ] Measure time-to-PR and human review effort.

---

## 5. Known caveats from this slice

- The public page snapshot is cached for 10 seconds and supports `ETag`/`304`; `Last-Modified` is not implemented.
- The deterministic kill-9 probe ran once; repeat it 100 times to catch rare races.
- The Reverb verification used one public-channel client and a 1k-connection load test; reconnect and Inertia live props are not tested.
- Auth has no email verification or password reset UI yet; API tokens are single-token per user.
- The search relevance benchmark uses a deterministic bag-of-words embedder, not a real embedding model.
- The 10k benchmark used one worker and the `log` mailer; real email provider throughput will differ.
- SQS/Cloud queues and worker concurrency 4/8/16 are not measured yet.
- Email uses the `log` mailer; Resend needs a verified domain and API key.
- The workflow is triggered by a console action, not an authenticated HTTP handler yet.
- No policies/auth yet; tenant scoping is enforced in the fan-out query and public route.
- The release benchmark is on a local Mac, not Laravel Cloud; treat it as a smoke test, not the vendor comparison.
- `laravel-rust 0.1.4` is beta; pin it and expect breaking changes.

---

## 6. Next immediate action

1. Wire Inertia live props and compare SSE; test Reverb reconnect after deploy.
2. Add email verification, password reset, and status-page/postmortem policies.
3. Replace the local embedder with a real provider and hand-label search relevance.
4. Run 10k fan-out on SQS/Cloud with worker concurrency 4/8/16.
5. Deploy to Laravel Cloud and run E2 at 1k/5k sustained load.
6. Verify provider-level duplicate suppression against Resend with the `Idempotency-Key` header.
7. Repeat the kill-9 probe 100 times.
