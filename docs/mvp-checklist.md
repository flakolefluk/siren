# Siren MVP Checklist

Derived from `docs/project-plan.md` §3.1. This is the live build tracker for the design-partner beta scope. See [`docs/08-current-state.md`](08-current-state.md) for the handoff and next loop candidates.

Legend: `[x]` done and covered by tests, `[~]` partial, `[ ]` not started.

## Tenancy and identity

- [x] Teams and memberships
- [x] Roles: owner, admin, responder, viewer
- [x] Team settings: branding and member role management
- [x] Session auth (email/password) with login rate limiting
- [x] Self-serve registration creates a team and owner membership
- [x] Email verification and password reset flows
- [x] GitHub / Google social login
- [x] API tokens
- [x] JSON API for incidents and services (list, declare, update)
- [x] Tenant context propagated into logs, jobs, and workflows

## Services and status pages

- [x] Service CRUD with status and ordering
- [x] Service groups
- [x] One status page per team at `/` for the default team and `/{team-slug}` for explicit teams
- [x] Branding: name, logo URL, accent color, support URL
- [x] Public incident history
- [x] Atom feed
- [x] Stratus gateway validation: HTTPS public page ETag/304 verified; 50/100/250 RPS × 60 s sustained with 0 errors after temporarily raising the gateway global rate limit (loop 9; WAN-dominated latency, 1k/5k RPS deferred)

## Incidents

- [x] Declare incident with title, impact, and initial state
- [x] Status lifecycle: investigating → identified → monitoring → resolved
- [x] Updates with publish/notify toggle
- [x] Affected services per incident with per-service impact
- [x] Resolve incident
- [x] Responder console: incident list, declare, publish update, audit trail
- [x] Timeline view with audit entries, public and internal updates
- [x] Internal notes excluded from public views

## Subscribers

- [x] Email subscription with double opt-in
- [x] Double opt-in and signed unsubscribe
- [x] Per-service subscriptions and fan-out filtering
- [x] Email delivery (log default; Resend by setting MAIL_MAILER=resend)
- [x] Stable Resend idempotency key across delivery retries (Siren Resend transport uses `delivery:<id>` as HTTP `Idempotency-Key`; mocked retry test + live Resend verification on temporary `laniapps.com`: 2 attempts → exactly 1 delivered email to `flakolefluk@gmail.com`, loop 11)
- [x] SMS through Telnyx behind a feature flag (log/fake default)
- [x] Delivery log in the responder console
- [x] Stratus managed queue validation: 10k fan-out on managed Valkey queue (concurrency 4), 10,003 deliveries sent, 0 failed/duplicates, 16.64 s publish-to-last-sent (loop 9; Resend duplicate suppression verified loop 11; SQS/Cloud comparison deferred post-MVP)

## Workflows

- [x] Incident lifecycle workflow (nudges, postmortem reminder/approval)
- [x] Subscriber fan-out workflow
- [x] Subscriber verification workflow with 48-hour expiry

## Realtime

- [x] Public status page broadcast over Reverb
- [x] Private team channel with membership authorization
- [x] Inertia live props for the responder incident page
- [x] SSE fallback for the public status page (reloads on reconnect/catch-up; live streaming is buffered by the Stratus gateway, so the page polls `/status-version` when SSE does not open promptly; browser harness `scripts/status-sse-browser.mjs` — see `docs/07`)
- [x] Runtime browser Reverb config injected from server `REVERB_*` env

## Search and memory

- [x] Keyword search with a console search page
- [x] Hybrid/semantic search behind a flag
- [x] Similar incidents panel
- [x] Pluggable embedder provider seam with local default (`EMBEDDING_PROVIDER`)
- [x] Hand-labeled relevance fixture/harness (local baseline + live OpenCode Go `text-embedding-3-small`: keyword 0.55, semantic 1.00, hybrid 1.00 recall@3/MRR; command `spike:search-relevance`; loop 10)
- [x] Stratus managed Postgres validation: 10k incidents on managed pgvector Postgres; seed 0.49 s, import 28.5 s, keyword avg 138.9 ms / semantic 17.5 ms / hybrid 245.3 ms (loop 9; 100k deferred post-MVP)

## Postmortems

- [x] Draft/review/publish state and approval workflow
- [x] Markdown editor with HTML escaping and sanitization
- [x] Attachments via local or S3-compatible storage

## Audit

- [x] Append-only incident audit events
- [x] Audit coverage: incidents, services, postmortems, memberships, team settings
- [x] CSV export and configurable retention pruning

## Feature flags

- [x] `ai_incident_summary`
- [x] `hybrid_search`
- [x] `sms_notifications` (flag; SMS delivery not built)
- [x] `new_status_page`
- [x] `custom_domains`

## Operations

- [x] Health check at `/up`
- [x] Structured JSON logs with request/job/workflow correlation
- [x] OpenTelemetry traces (feature enabled; configure OTEL_*)
- [x] Sentry error forwarding behind optional `SENTRY_DSN` (no-op when unset)
- [x] Failed-job CLI (`queue:failed/retry/forget/flush`)
- [x] Backup/restore runbook
