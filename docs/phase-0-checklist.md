# Phase 0 — Executable Checklist

> **Spike location:** [`siren/`](../siren)
> **Framework:** `laravel-rust 0.1.4`
> **Toolchain:** Rust 1.100.1, Laravel CLI 0.3.0, Node 26.12.1
> **Status:** Vertical slice working; load/realtime/search/cloud/upgrade experiments remain

This checklist turns [`phase-0-spike.md`](phase-0-spike.md) into concrete, runnable work. Check items off as evidence lands in the Fit Report.

---

## 0. Environment

- [x] Rust installed (`rustc 1.100.1`)
- [x] Laravel CLI installed (`0.3.0`)
- [x] Node/npm available (`26.12.1` / `11.20.0`)
- [x] Postgres 17.11 running locally on `127.0.0.1:5433` (container `siren-postgres`, database `siren`)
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
- [x] Public page sends `Cache-Control: public, max-age=10, s-maxage=10, stale-while-revalidate=60`
- [x] Public page lists services and only unresolved incidents
- [x] Console commands: `incidents:declare`, `incidents:update`
- [x] Durable fan-out workflow (`incidents.update-fanout`)
- [x] Durable incident lifecycle workflow (`incidents.lifecycle`) with 30-minute and 24-hour sleeps
- [x] Postmortem approval wait with typed token, 7-day timeout, and escalation
- [x] Duplicate start protection and duplicate resume no-op
- [x] Idempotent delivery creation (`incident-update:{id}:subscription:{id}`)
- [x] Queued delivery job with retries/backoff on the `notifications` queue
- [x] Email delivery through the `log` mailer (Resend-ready)
- [x] Subscriber verification check before sending
- [x] Tenant-scoped fan-out (a subscriber only receives their team's updates)
- [x] Tests: 15 passing (`cargo test`)

### Evidence

```text
cargo test                       15 passed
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
GET /siren -> 200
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

---

## 2. Experiment status

| # | Experiment | Status | Evidence / next step |
| --- | --- | --- | --- |
| E1 | Build and iteration speed | **Partial** | Incremental dev build `0.23s`; release build `2m09s`; release binary `62 MB`; disk after release build `4.1 GB free` |
| E2 | Public page throughput | **Partial** | Local `ab` after snapshot caching: 5,000 requests, 50 concurrent, **3,006 req/s**, p95 **23 ms**, p99 **27 ms**, 0 failures; RSS ~56 MB. Also 10,000 requests at 100 concurrent: 2,780 req/s, p95 66 ms. Needs Laravel Cloud 1k/5k sustained run and ETag |
| E3 | Workflow crash semantics | **Partial** | Lifecycle workflow sleeps/waits; 5 tests prove no step replay across advances, duplicate start returns existing, duplicate resume is `NotFound`, 7-day timeout escalates; real DB worker resumed after manual wake with `alert responders` still `tries=1`. Still need a true `kill -9` between external effect and checkpoint, plus `workflow::current_step().key()` idempotency test |
| E4 | 10k fan-out | **Partial** | 3 subscribers end-to-end; need 10k seeded deliveries and database/Redis/SQS comparison |
| E5 | Realtime | **Not started** | Needs `reverb` feature, Echo client, 1k connections, SSE fallback |
| E6 | Search | **Not started** | Needs `search` feature, pgvector, 10k incidents, embedder |
| E7 | Deploy/observe | **Not started** | Needs Laravel Cloud preview env, `/up`, OTLP, scale-to-zero |
| E8 | Upgrade cost | **Not started** | Pin `0.1.4`; run when `0.1.5+` lands |
| E9 | Tenant isolation | **Partial** | Tenant-scoped fan-out test passes; need auth/policies and cross-tenant HTTP tests |
| E10 | Agent delivery | **Partial** | The slice was built with the installed skills; measure a fresh agent PR next |

---

## 3. Run it locally

```bash
# Postgres (already running as siren-postgres; recreate if needed)
docker run -d --name siren-postgres \
  -e POSTGRES_HOST_AUTH_METHOD=trust \
  -e POSTGRES_DB=siren \
  -p 5433:5432 \
  -v siren-postgres-data:/var/lib/postgresql/data \
  postgres:17-alpine

export PATH="$HOME/.cargo/bin:$HOME/.laravel/bin:$PATH"
cd siren

laravel migrate
laravel db:seed
npm run build

# Web + queue + Vite
laravel dev
# or, for the release binary:
./target/release/siren
```

Open:

- `http://127.0.0.1:8000/siren` — public status page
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

- [ ] Add an `ETag`/`Last-Modified` header derived from the snapshot version.
- [ ] Run `ab`/k6 at 50, 1k, and 5k req/s for 5–10 minutes on Laravel Cloud.
- [ ] Record p50/p95/p99, RSS, CPU, cache hit rate, wake time.
- [ ] Compare against a minimal Laravel PHP page on the same plan.

### E3 — Workflow crash semantics

- [ ] Add a 3-step workflow with a 2-minute `run.sleep`.
- [ ] Kill the worker after step 1; restart; assert step 1 does not re-run.
- [ ] Kill during an external call; assert idempotency-key behavior.
- [ ] Duplicate `start().unique(...)` and duplicate `workflow::resume`.
- [ ] Deploy a new binary mid-sleep; assert resume.
- [ ] Repeat 100 times.

### E4 — 10k fan-out

- [ ] Seed 10,000 subscribers/subscriptions/deliveries.
- [ ] Run with `database`, `redis` (port 6380), and SQS/Cloud queues.
- [ ] Measure enqueue time, delivery p95, oldest job age, duplicates, failure recovery.
- [ ] Tune worker concurrency 4/8/16.

### E5 — Realtime

- [ ] Enable `reverb` Cargo feature; configure `REVERB_*`; run `laravel reverb:start`.
- [ ] Add a public channel for status page updates and a private channel for the console.
- [ ] Test 1,000 concurrent connections; measure update p95 and reconnect after deploy.
- [ ] Compare SSE (`EventStream`) with Reverb.

### E6 — Search

- [ ] Enable `search` feature; add `embedding(1536)` to incidents/postmortems.
- [ ] Enable pgvector; add vector column + HNSW index.
- [ ] Seed 10k incidents; `laravel search:import Incident`.
- [ ] Measure keyword and hybrid p95; hand-label 20 queries.
- [ ] Verify no cross-tenant results.

### E7 — Deploy/observe

- [ ] Laravel Cloud build: `cargo build --release`, `npm ci && npm run build`.
- [ ] Deploy: `siren migrate --force`.
- [ ] Enable worker + scheduler + managed Reverb/SQS.
- [ ] Configure OTLP/Sentry; verify HTTP → SQL → job → workflow traces.
- [ ] Test scale-to-zero wake and roll-forward deploy.

### E8 — Upgrade

- [ ] Wait for `0.1.5+`; upgrade in a branch.
- [ ] Measure compile errors, behavior changes, test failures, docs accuracy.
- [ ] Add `tests/framework_contract.rs` for routes/models/policies/workflows/Inertia.

### E9 — Auth and isolation

- [ ] Add session auth pages and a `Membership` model.
- [ ] Add `IncidentPolicy`, `StatusPagePolicy`, `PostmortemPolicy`.
- [ ] Add cross-tenant HTTP tests (404, not 403, where appropriate).
- [ ] Add API token guard for integrations.

### E10 — Agent delivery

- [ ] Give a fresh agent `AGENTS.md`, the seven skills, and the bundled docs.
- [ ] Ask for one CRUD resource with policy, validation, Inertia page, and tests.
- [ ] Measure time-to-PR and human review effort.

---

## 5. Known caveats from this slice

- The public page snapshot is cached for 10 seconds; `ETag`/`Last-Modified` are not implemented yet.
- The fan-out workflow uses one `create!` per subscription; bulk insert is required for 10k.
- Email uses the `log` mailer; Resend needs a verified domain and API key.
- The workflow is triggered by a console action, not an authenticated HTTP handler yet.
- No policies/auth yet; tenant scoping is enforced in the fan-out query and public route.
- The release benchmark is on a local Mac, not Laravel Cloud; treat it as a smoke test, not the vendor comparison.
- `laravel-rust 0.1.4` is beta; pin it and expect breaking changes.

---

## 6. Next immediate action

1. Deploy to Laravel Cloud and run E2 at 1k/5k sustained load.
2. Add a true `kill -9` workflow test between an external effect and its checkpoint, using `workflow::current_step().key()`.
3. Seed 10k subscribers and run E4 across database/Redis/SQS queues.
