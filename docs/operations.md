# Operations Runbook

## Deploy

The application ships as one Rust binary plus the frontend build and runtime directories.

1. Build:
   ```bash
   npm ci && npm run build
   cargo build --release
   ```
2. Ship `target/release/siren`, `public/build/`, `resources/views/`, `database/`, and a writable `storage/` next to the binary.
3. Run migrations:
   ```bash
   ./siren migrate --force
   ```
4. Start the server, a queue worker, and the scheduler:
   ```bash
   SERVER_HOST=0.0.0.0 ./siren
   ./siren queue:work --queue=notifications,default
   ./siren schedule:run   # every minute from cron/systemd timer
   ```
5. Run `./siren reverb:start` only when self-hosting WebSockets. Production normally uses managed Reverb.
6. Terminate TLS at a reverse proxy and forward to the port in `SERVER_PORT` (default `8000`). Point the load balancer health check at `/up`.

The Inertia root view injects `window.__SIREN_REVERB__` from `REVERB_APP_KEY`, `REVERB_HOST`, `REVERB_PORT`, and `REVERB_SCHEME`, so browser live props use the deployment's Reverb without a build-time `VITE_REVERB_*` rebuild. The public page uses SSE `/events` for direct/self-hosted deployments; when SSE does not open within 5 seconds (the Stratus gateway buffers long-lived responses), it switches to polling the no-store JSON `/status-version` endpoint every 15 seconds (see `docs/07-verification-log.md` loops 6–7).

Set `APP_ENV=production`, `APP_DEBUG=false`, `APP_URL`, `APP_KEY`, `DATABASE_URL`, and the mail/SMS/S3 credentials for the environment. Never reuse a local `APP_KEY` in production. `EMBEDDING_PROVIDER` defaults to `local` (deterministic local embedder); changing it requires registering that provider in `src/app.rs`.

## Observability

- **Structured logs:** set `LOG_FORMAT=json`. Every line carries the request, job, or workflow that produced it; request IDs are generated automatically. Set `LOG_LEVEL=info,app=debug,sqlx=warn` or `RUST_LOG` for filtering.
- **Tenant context:** web, console, and public handlers add `team_id` to the log context. Queued jobs inherit the dispatching context, so incident, fan-out, and delivery logs can be filtered per team.
- **Traces:** enable the `opentelemetry` feature on `laravel-rust` and set:
  ```ini
  OTEL_SERVICE_NAME=siren
  OTEL_EXPORTER_OTLP_ENDPOINT=https://otlp.example.com
  ```
  Sentry accepts OTLP; set `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` and `OTEL_EXPORTER_OTLP_TRACES_HEADERS` instead when exporting directly to it.
- **Errors:** the error handler logs server failures at `error`. Set `SENTRY_DSN` to forward errors, logs, and panic reports to Sentry; leaving it empty or unset disables the integration with no outbound traffic. Server failures are captured as Sentry error events, `info`+ logs and trace spans are forwarded through the Sentry tracing layers, and `SENTRY_TRACES_SAMPLE_RATE` (0.0–1.0, default `0.0`) controls trace sampling. The SDK also honors `SENTRY_ENVIRONMENT` and `SENTRY_RELEASE` when set. Tenant and request context stay attached to the forwarded logs. Tests force `SENTRY_DSN` empty so they never call out.
- **Queues:** `./siren queue:failed`, `queue:retry`, `queue:forget`, and `queue:flush` inspect and replay failed jobs.

## Backups

Back up three things:

1. **Postgres** (authoritative data: teams, incidents, updates, postmortems, subscriptions, audit events, jobs/workflows).
   - Nightly logical backup:
     ```bash
     pg_dump --format=custom --no-owner --file=siren-$(date +%F).dump "$DATABASE_URL"
     ```
   - Keep at least 30 daily, 12 weekly, and 12 monthly copies off-host.
   - For production, also enable continuous WAL archiving so you can restore to a point in time.
2. **Object storage** (postmortem attachments on S3 or compatible storage). Enable bucket versioning and lifecycle rules; do not rely on application servers for durability.
3. **Configuration** (`.env`, secrets, DNS, proxy config). Keep them in the team's secret manager, not in git.

### Restore drill

Run this quarterly against a scratch database:

```bash
createdb siren_restore
pg_restore --no-owner --dbname=siren_restore siren-2026-01-01.dump
DATABASE_URL=postgres://.../siren_restore ./siren migrate --force
DATABASE_URL=postgres://.../siren_restore SERVER_PORT=8099 ./siren
curl -fsS http://127.0.0.1:8099/up
```

Verify a status page renders, an incident loads, and a queued delivery sends through the log mailer. Record the restore duration and update this runbook when it changes materially.

## Incident checklist

- Status page slow or down: check `/up`, p99 latency, database connections, and queue backlog; scale the binary or database before restarting workers.
- Notification backlog: inspect `queue:failed`, retry transient provider failures, and confirm provider status pages.
- Bad deploy: roll back the binary, keep the database migrations (they are forward-only), and re-run the previous binary against the migrated schema.
