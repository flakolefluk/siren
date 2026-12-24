# Release notes

## v0.1.0 — 2026-12-23

Siren **v0.1.0** is the first tagged release: the MVP / design-partner beta of
a multi-tenant status page and incident communications app, built on Laravel
Rust `0.4.0` and dogfooded on Stratus.

### Highlights

- **Public status pages:** `/` for the default team and `/{team}` for explicit
  teams; cached snapshot with 10-second freshness, ETag/304 revalidation,
  public incident history, and Atom feed. Public SSE reloads on reconnect or
  catch-up, with `/status-version` polling fallback when a buffered gateway
  does not open SSE promptly.
- **Responder console:** session auth, email verification/password reset,
  GitHub/Google social login, teams and roles (owner/admin/responder/viewer),
  services and groups, incident state machine (`investigating` → `identified` →
  `monitoring` → `resolved`), public updates and internal notes, timeline and
  audit trail, postmortems with review/publish and attachments, feature flags,
  API tokens, and the JSON API.
- **Subscribers and delivery:** double opt-in email subscriptions, signed
  unsubscribe, per-service subscription filters, delivery log, email via
  log/Resend/SES, SMS behind the `sms_notifications` flag. `DeliverNotification`
  sends a stable `Idempotency-Key: delivery:<id>`; Siren's Resend transport uses
  it as the HTTP idempotency key so retries do not duplicate sends.
- **Durable workflows:** subscriber fan-out, incident lifecycle (nudges,
  postmortem reminder/approval/escalation), and subscriber verification with
  idempotent delivery rows and crash-safe workflow steps.
- **Search and memory:** pgvector keyword/semantic/hybrid search, similar
  incidents panel, and a pluggable embedder with a deterministic local default
  plus an OpenCode Go `text-embedding-3-small` (1536-dim) provider.
- **Realtime:** managed Reverb public/private channels, Inertia live props,
  runtime browser Reverb config from server `REVERB_*` env, and the public SSE
  fallback/polling path above.
- **Operations:** `/up` health check, structured logs with tenant/request/job
  correlation, OTel traces, optional Sentry forwarding, failed-job CLI
  (`queue:failed/retry/forget/flush`), and a backup/restore runbook. Stratus
  deployment uses managed Postgres 17 + pgvector, Valkey, a managed queue
  worker, and managed Reverb.

### Verified

- **Test suite:** 116 Rust tests (CI runs the full suite, formatting, clippy,
  frontend typecheck/lint/build); targeted browser harness
  `scripts/status-sse-browser.mjs` covers fast SSE, buffered polling fallback,
  and reconnect catch-up.
- **Stratus acceptance (loop 9, CX23 2 vCPU / 4 GB):** 10k incidents on managed
  pgvector Postgres (seed 0.49 s; `search:import` 28.5 s; keyword avg
  138.9 ms / semantic 17.5 ms / hybrid 245.3 ms); 10k fan-out on managed
  Valkey queue at concurrency 4 (10,003 sent, 0 failed, 0 duplicates, 16.64 s
  publish-to-last-sent); HTTPS public page 50/100/250 RPS × 60 s with 0 errors
  after temporarily raising the Stratus gateway global ceiling (restored);
  ETag/304 verified; production healthy during/after, temp resources removed.
- **Live embedding relevance (loop 10, OpenCode Go):** 12-incident/20-query
  fixture — keyword recall@3/MRR 0.55/0.55, semantic 1.00/1.00, hybrid
  1.00/1.00 (local deterministic baseline: 0.55/0.85/0.90).
- **Live Resend idempotency (loop 11):** temporary domain `laniapps.com`
  (`no-reply@laniapps.com`) to `flakolefluk@gmail.com`; two delivery attempts
  with the same `delivery:<id>` key produced exactly **one delivered email**.

### Compatibility and known limitations

- **Laravel Rust `0.4.0` beta:** pin the version and expect breaking changes in
  future 0.x releases.
- **Deferred post-MVP:** SQS/Cloud queue comparison (Stratus-managed Valkey is
  the production queue path; Stratus can attach external SQS-backed workers if
  revisited); 100k-incident search benchmark and sustained 1k/5k RPS runs on a
  dedicated host; post-beta backlog (multiple status pages/branding, custom
  domains/TLS, Slack/PagerDuty/Datadog integrations, billing, AI drafting,
  synthetic checks, on-call schedules, SSO, PDF/compliance exports).
- **Mail/search defaults:** production defaults to the `log` mailer and local
  deterministic embedder unless `MAIL_MAILER=resend`/`RESEND_API_KEY` or
  `EMBEDDING_PROVIDER=opencode-go`/`OPENCODE_API_KEY` are configured. Live
  embedding adds external API latency (~0.6 s/query from local dev).
- **Stratus host:** acceptance runs used the shared CX23 acceptance host on
  v0.4.0; later Stratus platform fixes (rate-limit docs, prebuilt-image deploy
  warnings, `env-delete` cert cleanup) are on Stratus main pending the next
  Stratus release/upgrade.
- **SMS:** Telnyx delivery remains behind the feature flag and requires
  credentials; log/fake is the default.

### Install / deploy

- **Stratus:** deploy the `main` branch through the Stratus app `siren`
  (environment `production`); the app uses the managed Postgres (`vector`
  extension), Valkey, queue worker (`queue:work --queue=notifications,default`),
  and managed Reverb resources shown in `docs/08-current-state.md`.
- **Self-host:** follow `docs/operations.md` (release binary + `public/build`,
  `resources/views`, `database`; `./siren migrate --force`; web, queue worker,
  and scheduler processes; Postgres 17 + pgvector and Redis/Valkey).
- **Upgrade notes:** migrations are forward-only; no destructive migration is
  included in this release. New optional environment variables are documented
  in `.env.example` (`EMBEDDING_PROVIDER`, `EMBEDDING_BASE_URL`,
  `EMBEDDING_MODEL`, `OPENCODE_API_KEY`, Resend settings).

### Verification records

See [`docs/mvp-checklist.md`](mvp-checklist.md), [`docs/07-verification-log.md`](07-verification-log.md)
(loops 9–11), and [`docs/08-current-state.md`](08-current-state.md).
