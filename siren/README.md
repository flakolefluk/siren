# Siren — Phase 0 Spike

A minimal Laravel Rust vertical slice for **Siren**, the status page and incident communications product described in [`../docs/project-plan.md`](../docs/project-plan.md).

This is a **spike**, not the production app. It exists to validate framework behavior, throughput, workflows, and developer velocity.

## What works

- Public status page: `GET /siren` (snapshot cached for 10 seconds, invalidated on incident changes)
- Health check: `GET /up`
- Framework version: `GET /api/version`
- Typed models: teams, services, incidents, incident updates, subscribers, subscriptions, deliveries
- Incident state machine with explicit transitions
- Console commands to declare and update incidents
- Durable fan-out workflow with idempotent delivery rows
- Durable incident lifecycle workflow with sleeps, postmortem approval, and timeout escalation
- Queued email delivery with retries and backoff
- Public Reverb broadcast on every incident update
- 10k load-test subscriber seeder and bulk delivery creation
- 17 passing tests

## Setup

```bash
# Postgres 17 on 5433
docker run -d --name siren-postgres \
  -e POSTGRES_HOST_AUTH_METHOD=trust \
  -e POSTGRES_DB=siren \
  -p 5433:5432 \
  -v siren-postgres-data:/var/lib/postgresql/data \
  postgres:17-alpine

export PATH="$HOME/.cargo/bin:$HOME/.laravel/bin:$PATH"

laravel migrate
laravel db:seed
npm install
npm run build
laravel dev
```

Open <http://127.0.0.1:8000/siren>.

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

## Realtime probe

```bash
./target/debug/siren reverb:start
# in another terminal:
REVERB_CHANNEL=status-page.1 node scripts/reverb-probe.mjs
# publish an update from the console or API; the client prints IncidentUpdated
```

Reverb is local-only; production uses Laravel Cloud's managed Reverb. See [`../docs/phase-0-checklist.md`](../docs/phase-0-checklist.md).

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
cargo clippy --all-targets
cargo test
npm run types:check
npm run check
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

## Caveats

- The public page queries on every request; snapshot caching comes next.
- Deliveries are created one-by-one; bulk insert is required for 10k fan-out.
- Email uses the `log` mailer; configure Resend for real delivery.
- No auth/policies yet; tenant scoping is enforced in queries.
- `laravel-rust 0.1.4` is beta.

See [`../docs/phase-0-checklist.md`](../docs/phase-0-checklist.md) for what remains.
