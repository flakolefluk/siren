# Siren — Project Plan

> **Status:** Draft for review
>
> **Framework:** Laravel Rust `0.x` (beta, released 2026-12-01)
>
> **Plan window:** 12 weeks from Week 0 (target Week 0: 2026-12-07)
>
> **Decision:** Time-boxed pilot; Phase 0 gates must pass before committing the full roadmap

---

## 0. TL;DR

Build **Siren**, a multi-tenant status page and incident communications product, on Laravel Rust.

Siren is not a generic CRUD app chosen to “try Rust.” It is a workload that maps almost one-to-one onto Laravel Rust’s differentiators:

| Siren requirement | Laravel Rust capability |
| --- | --- |
| Status pages idle at ~0 req/s, then burst to thousands during incidents | Tokio/Axum concurrency, low memory, fast scale-to-zero wake |
| Incident state transitions and tenant isolation must be correct at 3 a.m. | `#[model]` typed columns, enums, compile-time-checked policies |
| Multi-day incident lifecycle, postmortem approval, subscriber confirmation | First-party durable workflows with sleeps, waits, signed resume URLs |
| Fan-out to 10k+ subscribers with retries and no duplicates | Queues, batches, debounce, idempotency, failed-job inspection |
| Responders need live incident updates | Broadcasting, Inertia live props, public channels, SSE |
| “Have we seen this before?” over years of incidents | Built-in full-text and hybrid/semantic search |
| Small team, agent-assisted development | AGENTS.md, seven focused skills, version-matched docs in the crate |
| Fast internal console without an API | Inertia v3 + React/TypeScript/Tailwind |

The bet: **the status-page workload is the best possible stress test of the framework’s economics and correctness claims.** If it works here, it works for the rest of our product surface. If it does not, the pilot is cheap and the exit path is documented.

---

## 1. The bet

### 1.1 Product thesis

Status pages are a weird workload:

- They are **read-mostly and almost always idle**.
- When something breaks, traffic **spikes by orders of magnitude** and the page must not be the next thing that breaks.
- The content is **small, highly cacheable, and sensitive to staleness**.
- The work around the page — declaring incidents, updating subscribers, chasing postmortems — is **long-running, stateful, and easy to get wrong**.
- Buyers increasingly pay per subscriber or per seat, even though public viewers cost almost nothing to serve.

Siren’s wedge:

1. **Pay for incidents, not impressions.** Unlimited public viewers on every plan; pricing scales with active incidents, responders, and notification volume.
2. **Multi-brand status pages.** Agencies and fractional SREs can run 20 client brands from one account.
3. **Institutional memory.** Hybrid search across incidents and postmortems, so the next on-call engineer finds the last time this happened.
4. **Fast by construction.** Server-rendered public pages, aggressive caching, a Rust binary that scales to zero, and a real-time responder console.
5. **Boring reliability.** Durable workflows, idempotent notifications, audit trails, and no hand-rolled cron state machines.

### 1.2 Why this is a Laravel Rust project

The framework’s published benchmarks (vendor numbers, unverified) are:

- **1,774 req/s** peak vs **97 req/s** for Laravel PHP
- **62 ms** vs **78 ms** median latency
- **16 MB** vs **134 MB** memory
- **154 ms** vs **712 ms** median wake from scale-to-zero

Those numbers matter most for exactly this workload: a public page that is cold most of the day, wakes on demand, and absorbs a spike while the rest of the company is already having a bad day. A PHP app can absolutely run a status page; the question is whether we can offer **unlimited viewers, aggressive scale-to-zero, and a low price** while keeping the page fast. That is an economics question, and the framework’s runtime profile is the lever.

The second lever is correctness. Incident state, tenant boundaries, notification idempotency, and postmortem approval are exactly the places where “it compiled” is worth more than “it passed a happy-path test.” Laravel Rust’s typed models, typed columns, compile-time-checked policies, and durable workflow steps reduce the class of bugs that wake people up.

The third lever is scope. A small team cannot rebuild auth, queues, workflows, search, realtime, Inertia, mail, testing, and observability from scratch on raw Axum. Laravel Rust provides the batteries without hiding the runtime.

### 1.3 What “justified” means

This plan is only successful if we can answer **yes** to these questions with evidence:

1. **Runtime:** Can a release build serve a cached status page at <100 ms p95 under a realistic incident spike, at a lower cost per million views than our Laravel PHP baseline?
2. **Correctness:** Do durable workflows execute each step exactly once under worker kills, deploys, and duplicate webhooks — including external side effects?
3. **Velocity:** Can two product engineers plus agents ship a vertical slice in one week and a beta in ten, without spending more than 15% of capacity on framework workarounds?
4. **Operability:** Can we deploy, migrate, scale to zero, observe, and roll forward without a dedicated Rust platform team?
5. **Exit:** If the beta goes badly, can we move the domain and data out in under ten engineer-weeks?

If any answer is no, we either narrow the project (for example, use Laravel Rust only for the public read path) or fall back to Laravel PHP. The decision is deliberately reversible.

---

## 2. Market and user

### 2.1 Beachhead

**Segment:** SaaS companies with 5–100 engineers, 10–200 services, and a public trust obligation; plus agencies and fractional SREs managing multiple client brands.

**Primary buyer:** VP Engineering / Head of Platform / SRE lead.

**Primary users:**

- On-call engineer declaring and updating incidents.
- Support lead watching the public page and subscriber replies.
- Engineering manager running the postmortem.
- Agency operator managing many client status pages.

**Jobs to be done:**

- “When something breaks, tell customers what is happening without thinking about infrastructure.”
- “Give me one place to see whether my services are up, without paging through five dashboards.”
- “When this breaks again, show me what we did last time.”
- “Let me give clients a branded status page without buying a separate tool per client.”

### 2.2 Why now

- Status pages are becoming a trust requirement, not a nice-to-have.
- Incident tooling is consolidating and pricing is moving upmarket.
- AI-assisted incident summaries and postmortems are becoming table stakes, but they need reliable incident data underneath.
- Laravel Rust’s beta makes the “batteries + Rust economics” combination newly available.

### 2.3 Non-customer

- Enterprises requiring SAML SSO, SOC 2 Type II, and custom MSAs on day one. These are post-GA.
- Teams that want synthetic monitoring and on-call scheduling in the same product. We integrate later; we do not build it first.
- Hobby projects with no public audience. They will not pay enough to justify the support burden.

---

## 3. Scope

### 3.1 MVP (design-partner beta)

**Tenancy and identity**

- Teams, memberships, roles: owner, admin, responder, viewer.
- Email/password auth, email verification, password reset.
- Optional GitHub and Google social login for responders.
- API tokens for CLI and integrations (hashed at rest).
- Tenant context propagated into jobs and workflows.

**Services and status pages**

- Services (components), service groups, ordering.
- One status page per team in MVP; multiple pages per team post-beta.
- Path-based public URL: `https://siren.example/{team-slug}`.
- Branding: name, logo, accent color, support URL.
- Public incident history and RSS/Atom feed.

**Incidents**

- Declare incident with title, impact, affected services, initial update.
- Status lifecycle: investigating → identified → monitoring → resolved.
- Updates with publish/notify toggle.
- Service impact per incident.
- Resolve incident.
- Timeline view with audit entries.
- Internal notes that never appear on the public page.

**Subscribers**

- Email subscription with double opt-in and signed unsubscribe.
- Per-status-page and per-service subscriptions.
- Email delivery through Resend; SMS through Telnyx behind a feature flag.
- Delivery log with retries and failure reasons.

**Workflows**

- Incident lifecycle workflow: nudge responders if no update within 30 minutes; postmortem reminder 24 hours after resolution; wait for postmortem approval.
- Subscriber fan-out workflow: segment recipients, enqueue in batches, track completion.
- Subscriber verification workflow with expiry.

**Realtime**

- Public page updates over SSE and/or public Reverb channel.
- Responder dashboard live incident list and active incident banner via Inertia live props.
- Presence channel for “who is viewing this incident” post-beta.

**Search and memory**

- Keyword search over incidents and postmortems.
- Hybrid/semantic search behind a feature flag, backed by Postgres + pgvector.
- “Similar incidents” panel on the incident page.

**Postmortems**

- Draft, review, publish.
- Markdown editor with server-side sanitization.
- Attachments via S3-compatible storage.
- Publish approval through a signed workflow resume URL.
- Export to Markdown/PDF post-beta.

**Audit**

- Append-only audit events for incident, status page, membership, and postmortem changes.
- CSV export.
- Retention policy configurable per team.

**Feature flags**

- `ai_incident_summary`
- `hybrid_search`
- `sms_notifications`
- `new_status_page`
- `custom_domains`
- Rich values for status-page theme experiments.

**Operations**

- Health check at `/up`.
- JSON logs, request IDs, OpenTelemetry traces, Sentry errors.
- Queue dashboard or failed-job CLI.
- Backup/restore runbook.

### 3.2 Explicit non-goals for MVP

- Synthetic monitoring / uptime checks.
- On-call schedules, escalation policies, and paging.
- Mobile apps.
- SAML/SCIM.
- Billing and self-serve checkout. Design partners are invoiced manually.
- Custom domains with automatic TLS. Path-based pages first; custom domains are a fast follow.
- AI-generated customer-facing updates without human approval.
- Full incident.io/PagerDuty integration marketplace.

### 3.3 Post-beta backlog

- Custom domains and automatic TLS.
- Multiple status pages per team and per-brand theming.
- Slack app with incident actions.
- PagerDuty/Datadog/Grafana integrations.
- Synthetic checks.
- On-call schedules.
- Public API and Terraform provider.
- SAML SSO and audit-log streaming.
- Billing via Stripe.
- AI postmortem drafting and incident summarization with human approval.
- Status page subscriber digests and RSS webhooks.
- PDF exports and compliance reports.

---

## 4. Why Laravel Rust: capability mapping

This is the core justification. Each row is a real Siren requirement, the framework feature that addresses it, and the doc evidence.

| # | Siren requirement | Laravel Rust feature | Why it matters | Doc |
| --- | --- | --- | --- | --- |
| 1 | Absorb incident spikes without overprovisioning | Axum + Tokio, single binary, low memory, fast wake | Public pages are idle then viral; scale-to-zero economics only work if wake is fast | [Installation](https://laravel.com/rust/docs/installation), [Deployment](https://laravel.com/rust/docs/deployment) |
| 2 | Incident status, impact, and tenant IDs cannot drift | `#[model]` typed structs, typed columns, enums, `Uuid`/`Timestamp`/`Decimal` | Wrong-column comparisons fail at compile time; schema mismatches fail the build | [Models](https://laravel.com/rust/docs/models) |
| 3 | Every read/write is tenant-scoped | Policies with compile-time-checked method references, `user.authorize(IncidentPolicy::update, &incident)` | Misspelled abilities and wrong model types are compile errors | [Authorization](https://laravel.com/rust/docs/authorization) |
| 4 | Incident lifecycle spans days and deploys | `#[workflow]`, `run.step`, `run.sleep`, `run.wait_for`, inboxes, signed resume URLs, unique starts | One async function replaces cron jobs, status columns, and sweep commands | [Workflows](https://laravel.com/rust/docs/workflows) |
| 5 | 10k subscribers need fan-out, retries, and no duplicates | Queues, `queue::bulk`, batches, debounce, backoff, failed jobs, idempotency keys | A provider outage must not lose or duplicate notifications | [Queues](https://laravel.com/rust/docs/queues) |
| 6 | Responders need live updates; public page must refresh | Broadcasting, public/private/presence channels, Inertia live props, SSE | No hand-rolled WebSocket plumbing; live props refresh only changed data | [Broadcasting](https://laravel.com/rust/docs/broadcasting), [Inertia](https://laravel.com/rust/docs/inertia), [Responses](https://laravel.com/rust/docs/responses) |
| 7 | “Have we seen this before?” | Full-text + semantic + hybrid search, pgvector, sync/import commands | One API across database, Meilisearch, Typesense, Turbopuffer | [Search](https://laravel.com/rust/docs/search) |
| 8 | Internal console without maintaining an API | Inertia v3 + React/TS/Tailwind; deferred/lazy/live props | One monolith, no REST/GraphQL schema to keep in sync | [Inertia](https://laravel.com/rust/docs/inertia) |
| 9 | Public page must be fast, SEO-friendly, and tiny | Jinja/MiniJinja views, layouts, components, escaping, fragments, HTMX | Server-rendered HTML with almost no client JS | [Views](https://laravel.com/rust/docs/views), [Templates](https://laravel.com/rust/docs/templates) |
| 10 | Gradual rollout of AI, SMS, custom domains | `#[flag]`, per-user/team scopes, rich values, `RequireFeature`, shared props | Flags are stored and consistent, not env-var guesswork | [Feature Flags](https://laravel.com/rust/docs/feature-flags) |
| 11 | Auth, verification, password reset, social login | Session guard, `Authenticatable`, `#[laravel::auth::page]`, Google/GitHub/Microsoft OAuth | Avoids a month of auth plumbing | [Authentication](https://laravel.com/rust/docs/authentication), [Social Login](https://laravel.com/rust/docs/social-login) |
| 12 | Email, SMS, Slack notifications | Mail (Resend/SES), SMS (Telnyx), Slack, `#[notification]` | One notification definition, multiple channels | [Mail](https://laravel.com/rust/docs/mail), [Notifications](https://laravel.com/rust/docs/notifications), [SMS](https://laravel.com/rust/docs/sms) |
| 13 | Test incident state, workflows, and tenant isolation | `#[laravel::test]`, isolated DB, parallel tests, fakes, time travel, workflow tests | Confidence to change state machines and fan-out code | [Testing](https://laravel.com/rust/docs/testing) |
| 14 | Operate without a platform team | `/up`, graceful shutdown, trusted proxies, JSON logs, OTLP traces, Sentry | Production behavior is documented and observable | [Deployment](https://laravel.com/rust/docs/deployment), [Logging](https://laravel.com/rust/docs/logging), [Tracing](https://laravel.com/rust/docs/tracing) |
| 15 | Agents should write idiomatic code | AGENTS.md, seven skills, bundled version-matched docs | Small team can parallelize feature work | [Development](https://laravel.com/rust/docs/development) |

### 4.1 What Laravel Rust does *not* solve

We should be explicit so the plan is credible:

- **No billing.** Stripe integration is ours.
- **No SMTP transport.** Use Resend (no Cargo feature) or SES (feature). This is a deliverability and vendor decision, not a blocker.
- **SMS is Telnyx-only.** Fine for MVP; abstract the sender.
- **Reverb is local-only in the docs.** Production WebSockets go through Laravel Cloud’s managed Reverb. If we need to self-host Reverb in production, that is an open question.
- **No built-in synthetic monitoring.** Not in scope.
- **Beta API churn.** Pin exact versions, expect breaking changes, budget upgrade time.
- **Smaller hiring pool.** Mitigate with agents, pairing, and keeping domain code simple.

---

## 5. Alternatives and decision matrix

### 5.1 Alternatives considered

| Option | Strengths | Weaknesses for Siren |
| --- | --- | --- |
| **Laravel PHP** | Mature, huge ecosystem, easy hiring, first-party everything | Runtime economics for bursty public pages; weaker compile-time DB/type safety; wake time |
| **Laravel Rust** | Rust economics + Laravel batteries; typed models; workflows; Inertia; agent docs | Beta; smaller ecosystem; compile times; no SMTP; Reverb prod via Cloud |
| **Phoenix/Elixir** | Excellent realtime, fault tolerance, Oban workflows, low memory | Smaller hiring pool; different paradigm; less batteries-included frontend; team ramp |
| **Next.js/Node** | Best frontend DX; huge ecosystem | No first-party durable workflows; weaker DB typing; memory per connection; more glue |
| **Go + templ/HTMX** | Simple runtime, fast, easy deploy | Rebuild auth/queues/workflows/testing; less expressive type system; more boilerplate |
| **Raw Axum + SQLx** | Maximum control and performance | 3–6 months rebuilding batteries; no Inertia/auth/workflows/search; agent docs absent |

### 5.2 Directional scorecard

Weights reflect Siren’s needs, not a general framework ranking. Scores are 1–5 and deliberately coarse.

| Criterion | Weight | Laravel Rust | Laravel PHP | Phoenix | Next.js | Go |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Burst/scale-to-zero economics | 20 | 5 | 2 | 4 | 3 | 5 |
| Durable workflows | 15 | 5 | 3 | 5 | 2 | 2 |
| Realtime | 10 | 4 | 4 | 5 | 3 | 3 |
| Type safety / correctness | 10 | 5 | 2 | 3 | 3 | 4 |
| Batteries / full-stack scope | 15 | 5 | 5 | 4 | 3 | 2 |
| Ecosystem maturity | 10 | 2 | 5 | 4 | 5 | 5 |
| Beta/stability risk (inverse) | 10 | 2 | 5 | 4 | 4 | 5 |
| Hiring / onboarding | 5 | 2 | 5 | 2 | 5 | 4 |
| Ops simplicity | 5 | 4 | 4 | 3 | 3 | 3 |
| **Weighted total** | **100** | **4.10** | **3.65** | **4.00** | **3.15** | **3.65** |

**Interpretation:** Laravel Rust wins narrowly on the weighted criteria, mainly because Siren needs burst economics, durable workflows, and batteries simultaneously. Phoenix is the closest alternative and would win if realtime/fault tolerance outweighed frontend batteries and Rust economics. Laravel PHP wins on maturity and hiring; it is the fallback if Phase 0 fails.

**Confidence:** Low until Phase 0. The benchmark numbers are vendor-published and measured on Laravel Cloud with a specific workload. We must reproduce the parts that matter to Siren.

---

## 6. Architecture

### 6.1 Runtime topology

```mermaid
flowchart TB
    subgraph Browser
        PUB[Public status page<br/>server-rendered HTML + SSE/Echo]
        APP[Responder console<br/>Inertia + React + TypeScript]
    end

    subgraph LaravelCloud[Laravel Cloud]
        WEB[Web process<br/>Axum/Tokio single binary]
        WORKER[Queue worker<br/>same binary: queue:work]
        SCHED[Scheduler<br/>schedule:run every minute]
        REVERB[Managed Reverb<br/>WebSockets]
    end

    subgraph Data
        PG[(Postgres<br/>+ pgvector)]
        REDIS[(Valkey / Redis)]
        S3[(Object storage)]
        QUEUE[(SQS / Cloud queues<br/>or database queue)]
    end

    subgraph Providers
        RESEND[Resend / SES]
        TELNYX[Telnyx]
        SLACK[Slack]
        OPENAI[Embedding provider]
        OTEL[Sentry / Grafana OTLP]
    end

    PUB --> WEB
    APP --> WEB
    APP <--> REVERB
    PUB <--> REVERB
    WEB --> PG
    WEB --> REDIS
    WEB --> S3
    WEB --> QUEUE
    WORKER --> QUEUE
    WORKER --> PG
    WORKER --> RESEND
    WORKER --> TELNYX
    WORKER --> SLACK
    WORKER --> OPENAI
    SCHED --> WORKER
    WEB --> OTEL
    WORKER --> OTEL
```

### 6.2 Why a monolith

- One deployable binary, one migration set, one test suite.
- The public page and internal console share models, policies, and incident state.
- Inertia removes the API boundary; no OpenAPI schema to drift.
- A worker process runs the same binary with `queue:work`.
- The scheduler is one cron entry: `* * * * * ./siren schedule:run`.

### 6.3 Public read path

The public page is the hot path. Design it as a separate, boring, cacheable path:

1. Resolve the status page by slug or domain (`route.domain("{account}.siren.example")` for custom domains later).
2. Load a **snapshot** of the page: services, current statuses, active incidents, recent history.
3. Cache the snapshot with `cache::remember` and/or a `status_page_snapshots` row keyed by page ID and version.
4. Serve a server-rendered Jinja view with `Cache-Control: public, s-maxage=10, stale-while-revalidate=60`, `ETag`, and `Last-Modified`.
5. On any change, invalidate the snapshot and broadcast an event.
6. The browser patches the page via SSE or a public Reverb channel; no full reload.

Why this shape:

- A cache hit touches no incident tables.
- A CDN absorbs most of the spike.
- The origin can scale to zero when nobody is looking.
- The HTML is SEO-friendly and works without JavaScript.

### 6.4 Internal console

- Inertia v3 + React + TypeScript + Tailwind + Vite Plus.
- Shared props: current user, team, features, flash, unread incident count.
- Deferred props for expensive panels (subscriber counts, delivery stats).
- Live props for the active incident and incident list.
- Optimistic UI only for low-risk actions (acknowledge, filter); incident updates wait for the server.
- Forms use Inertia’s validation errors and old input; no client-side validation library as the source of truth.

### 6.5 Tenancy

- One `Team` per tenant; every domain row carries `team_id`.
- Middleware `IdentifyTenant` resolves the team from the session (app) or slug/domain (public), adds `tenant` to the Laravel context, and rejects mismatches.
- Jobs and workflows inherit context values from the dispatching request; logs and errors carry the tenant.
- Policies enforce membership and role on every mutating route.
- Every query that can cross tenants includes an explicit `team_id` filter. A test helper asserts that cross-tenant IDs return 404, not 403, where appropriate.
- API tokens are team-scoped and hashed at rest.

### 6.6 Background work

| Work | Mechanism | Why |
| --- | --- | --- |
| Email/SMS/Slack delivery | Queued job per delivery, `tries`, `backoff`, `timeout`, idempotency key | Provider outages must not lose or duplicate |
| Fan-out to 10k subscribers | Workflow step + `queue::bulk` in batches of 500 | Bounded memory, retryable, observable |
| Incident lifecycle | Durable workflow with inbox, sleeps, waits | Survives deploys/restarts; no cron state machine |
| Postmortem approval | Workflow `wait_for` + signed resume URL | Human-in-the-loop without a custom approval table |
| Search sync | Queued, debounced sync (`SEARCH_QUEUE=true`) | Slow search service never delays a write |
| Digest emails | Scheduled job | One cron entry for the whole app |
| Audit export | Queued job + streamed download | Large exports don’t block requests |
| Pruning | Scheduled command | Deliveries, sessions, failed jobs, workflow data |

### 6.7 Realtime

- **Internal console:** private channel `team.{team_id}.incidents`; Inertia live props refresh the incident list and active incident. Presence channel post-beta.
- **Public page:** public channel `status-page.{page_id}` for published updates; SSE as the fallback and the simplest path if Reverb is unavailable in a preview environment.
- **Event authorization:** `src/routes/channels.rs` authorizes private channels by team membership; public channels expose only already-public data.
- **Throttling:** public live props throttle to 1–5 seconds; broadcast payloads include only fields every subscriber may see.
- **Delivery:** broadcasts go through the queue; for time-critical public updates, publish immediately after commit.

### 6.8 Search

- Start with `SEARCH_ENGINE=database` for MVP: no extra service, no index drift.
- Add `embedding(dimensions = 1536)` and an `embed_with` callback for hybrid search behind `hybrid_search`.
- Store embeddings in Postgres with pgvector (`table.vector("embedding", 1536).nullable().index()`).
- Index only resolved incidents and published postmortems; `indexed()` excludes drafts and internal notes.
- Every search query includes `team_id`; cross-tenant search is a security test.
- `SEARCH_QUEUE=true` in production; debounce and row locks live in a shared cache.
- Backfill with `laravel search:import Incident` and `laravel search:import Postmortem`.

### 6.9 Auth and authorization

- Session guard for the web console; `Authenticatable` on `User`.
- Email verification required to declare incidents; viewers can browse.
- Social login for GitHub and Google; Microsoft post-beta.
- Policies: `TeamPolicy`, `IncidentPolicy`, `StatusPagePolicy`, `PostmortemPolicy`, `SubscriberPolicy`.
- Compile-time-checked abilities: `user.authorize(IncidentPolicy::update, &incident)`.
- Public subscriber actions use signed URLs and rate limits, not accounts.
- API tokens: `RequestGuard` reading `Authorization: Bearer`, SHA-256 hash at rest, team scope.

### 6.10 Observability

- `/up` health check for the load balancer.
- Request IDs and tenant/user context on every log line.
- JSON logs to stderr; Cloud collects them.
- OpenTelemetry traces to Sentry/Grafana: HTTP, SQLx, queues, workflows, steps, outgoing HTTP, cache, Redis.
- Metrics dashboards: RPS, p50/p95/p99, 5xx rate, DB pool, queue depth, job failures, workflow runs by status, delivery success by channel, cache hit rate, Reverb connections.
- Alerts: public 5xx >0.5% for 5 min; queue oldest >5 min; workflow failed >0; delivery failure >2%; DB pool >80%; p95 >200 ms.
- Runbooks: incident, queue backlog, provider outage, DB failover, deploy rollback, restoring a backup.

---

## 7. Data model

### 7.1 Diagram

```mermaid
erDiagram
    TEAMS ||--o{ MEMBERSHIPS : has
    USERS ||--o{ MEMBERSHIPS : joins
    TEAMS ||--o{ SERVICES : owns
    TEAMS ||--o{ STATUS_PAGES : owns
    STATUS_PAGES ||--o{ STATUS_PAGE_SERVICES : displays
    SERVICES ||--o{ STATUS_PAGE_SERVICES : appears_on
    TEAMS ||--o{ INCIDENTS : has
    INCIDENTS ||--o{ INCIDENT_UPDATES : has
    INCIDENTS ||--o{ INCIDENT_SERVICES : affects
    SERVICES ||--o{ INCIDENT_SERVICES : impacted
    INCIDENTS ||--o| POSTMORTEMS : has
    STATUS_PAGES ||--o{ SUBSCRIPTIONS : has
    SUBSCRIBERS ||--o{ SUBSCRIPTIONS : holds
    SUBSCRIPTIONS ||--o{ DELIVERIES : receives
    INCIDENT_UPDATES ||--o{ DELIVERIES : notifies
    TEAMS ||--o{ AUDIT_EVENTS : records
    TEAMS ||--o{ STATUS_PAGE_SNAPSHOTS : caches
```

### 7.2 Core tables

| Table | Key columns | Notes |
| --- | --- | --- |
| `teams` | `id`, `name`, `slug`, `plan`, `created_at` | Slug is unique; custom domain later |
| `users` | `id`, `name`, `email`, `password`, `email_verified_at`, `provider`, `provider_id` | `PasswordHash`, `RememberToken` skipped from serialization |
| `memberships` | `team_id`, `user_id`, `role` | Unique `(team_id, user_id)` |
| `services` | `id`, `team_id`, `name`, `slug`, `description`, `status`, `position` | `status` is a typed enum |
| `status_pages` | `id`, `team_id`, `slug`, `name`, `branding`, `visibility`, `created_at` | One per team in MVP |
| `status_page_services` | `status_page_id`, `service_id`, `display_name`, `position` | Ordering and rename |
| `incidents` | `id`, `team_id`, `title`, `summary`, `status`, `impact`, `started_at`, `resolved_at`, `created_by` | Typed enums; searchable |
| `incident_updates` | `id`, `incident_id`, `status`, `body`, `published_at`, `author_id`, `notify` | Public vs internal |
| `incident_services` | `incident_id`, `service_id`, `impact` | Per-service impact |
| `subscribers` | `id`, `email`, `email_hash`, `phone`, `verified_at`, `unsubscribe_token` | Email/phone optional per channel |
| `subscriptions` | `id`, `subscriber_id`, `status_page_id`, `channel`, `service_filter`, `created_at` | Unique subscriber/page/channel |
| `deliveries` | `id`, `subscription_id`, `incident_update_id`, `channel`, `status`, `provider_id`, `attempts`, `error`, `idempotency_key` | Unique idempotency key |
| `postmortems` | `id`, `incident_id`, `status`, `content`, `published_at`, `approved_by` | Draft/review/published |
| `audit_events` | `id`, `team_id`, `actor_id`, `action`, `subject_type`, `subject_id`, `metadata`, `ip`, `created_at` | Append-only |
| `status_page_snapshots` | `status_page_id`, `version`, `payload`, `updated_at` | Optional read optimization |
| `attachments` | `id`, `team_id`, `owner_type`, `owner_id`, `disk`, `path`, `mime`, `size` | S3/Cloud storage |

Framework tables (created by macros):

- `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs` — `laravel::queue::tables!()`
- `cache`, `cache_locks` — `laravel::cache::tables!()`
- `sessions` — `laravel::session::table!()`
- `features` — `laravel::feature::table!()`
- `workflow_runs`, `workflow_steps`, `workflow_waits`, `workflow_resumes`, `workflow_attributes` — `laravel::workflow::tables!()`

### 7.3 Typed domain enums

```rust
#[derive(Enum, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum IncidentStatus {
    Investigating,
    Identified,
    Monitoring,
    Resolved,
}

#[derive(Enum, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Impact {
    None,
    Minor,
    Major,
    Critical,
}

#[derive(Enum, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Channel {
    Email,
    Sms,
    Slack,
    Webhook,
}
```

All state transitions go through a domain function with tests:

```rust
impl IncidentStatus {
    pub fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Investigating, Self::Identified)
                | (Self::Investigating, Self::Monitoring)
                | (Self::Investigating, Self::Resolved)
                | (Self::Identified, Self::Monitoring)
                | (Self::Identified, Self::Resolved)
                | (Self::Monitoring, Self::Resolved)
        )
    }
}
```

### 7.4 Indexes and constraints

- `incidents (team_id, status, started_at desc)`
- `incidents (team_id, resolved_at desc)` for history
- `incident_updates (incident_id, published_at desc)`
- `deliveries (incident_update_id, status)`
- Unique `deliveries (idempotency_key)`
- Unique `subscriptions (subscriber_id, status_page_id, channel)`
- `audit_events (team_id, created_at desc)`
- `status_page_snapshots (status_page_id)` primary key
- Foreign keys with `cascade_on_delete` where appropriate; audit events are never cascaded.

---

## 8. Core flows

### 8.1 Declaring an incident and fanning out an update

```text
POST /app/incidents
  → Authenticate + RequireVerifiedEmail
  → Validate<StoreIncident>
  → authorize(IncidentPolicy::create)
  → db::transaction:
       create incident
       create initial update
       update service statuses
       write audit event
  → dispatch IncidentDeclared (after commit)
  → IncidentLifecycle { incident_id }.start().unique("incidents.{id}.lifecycle")
  → redirect to incident show
```

Update flow:

```text
POST /app/incidents/{incident}/updates
  → authorize(IncidentPolicy::update)
  → validate status transition
  → db::transaction:
       create incident_update
       update incident status/resolved_at
       update service statuses
       write audit event
  → dispatch IncidentUpdated (after commit)
  → IncidentUpdateFanOut { update_id }.start().unique("incident-update.{id}")
  → broadcast on team + public channels
  → resume IncidentLifecycle inbox with UpdatePosted
```

Fan-out workflow:

```rust
#[workflow(name = "incidents.update-fanout")]
impl IncidentUpdateFanOut {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let recipients = run
            .step("load recipients", self.load_recipients())
            .await?;

        for (index, chunk) in recipients.chunks(500).enumerate() {
            let ids = chunk.to_vec();
            run.step(format!("enqueue batch {index}"), async move {
                queue::bulk(ids.into_iter().map(|id| DeliverNotification {
                    delivery_id: id,
                }))
                .on_queue("notifications")
                .await?;
                Ok(())
            })
            .await?;
        }

        Ok(())
    }
}
```

Delivery job:

```rust
#[derive(Queueable)]
pub struct DeliverNotification {
    pub delivery_id: i64,
}

#[job(
    queue = "notifications",
    tries = 5,
    backoff = [10.seconds(), 1.minutes(), 5.minutes()],
    timeout = 30.seconds()
)]
impl DeliverNotification {
    async fn handle(self) -> laravel::Result<()> {
        let delivery = Delivery::find_or_fail(self.delivery_id).await?;

        if delivery.status == DeliveryStatus::Sent {
            return Ok(());
        }

        // Provider call uses delivery.idempotency_key.
        // Mark sent/failed and record provider id.
        Ok(())
    }
}
```

**Idempotency:** every delivery has a unique key. The job checks the delivery row before calling the provider and records the provider’s idempotency key. A retry after a timeout does not send twice.

### 8.2 Incident lifecycle workflow

```rust
#[derive(Queueable)]
pub struct IncidentLifecycle {
    pub incident_id: i64,
}

#[workflow(name = "incidents.lifecycle")]
impl IncidentLifecycle {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("notify responders", self.notify_responders()).await?;

        let updates = run.inbox_for::<UpdatePosted>(
            incident_updates(self.incident_id),
        );

        loop {
            match updates.next().timeout(30.minutes()).await? {
                Some(update) if update.status == IncidentStatus::Resolved => break,
                Some(_) => continue,
                None => {
                    run.step("nudge for update", self.nudge()).await?;
                }
            }
        }

        run.sleep(24.hours()).named("postmortem grace period").await?;
        run.step("create postmortem draft", self.create_draft()).await?;

        let approval = run
            .wait_for::<PostmortemApproval>(postmortem_approval(self.incident_id))
            .timeout(7.days())
            .await?;

        match approval {
            Some(PostmortemApproval::Approved) => {
                run.step("publish postmortem", self.publish()).await?;
            }
            Some(PostmortemApproval::Rejected { reason }) => {
                run.step("request changes", self.request_changes(reason)).await?;
            }
            None => {
                run.step("escalate overdue postmortem", self.escalate()).await?;
            }
        }

        Ok(())
    }
}
```

**Rules we enforce in code review:**

- Every step name is unique within a run; include IDs in loops.
- Workflow structs store IDs, not models, when rows can change during sleeps.
- External side effects use idempotency keys; a step is not a transaction around the provider.
- `purge_when_finished` for any workflow handling sensitive data.
- Stable workflow `name` before production; renaming without it orphans runs.

### 8.3 Postmortem approval

1. Workflow creates a draft and emails the incident commander a signed `workflow::resume_url`.
2. The URL embeds `PostmortemApproval` and expires in 7 days.
3. The approval page requires authentication and `PostmortemPolicy::approve`.
4. On submit, `workflow::resume(token, approval)` delivers the decision.
5. If the run already finished, the page shows “already decided” rather than resuming a future run.
6. The email link alone is not authorization; the route is protected by `Authenticate`.

This is exactly the human-in-the-loop pattern the docs support, and it removes the need for a bespoke approvals table/state machine.

### 8.4 Subscriber double opt-in and unsubscribe

```text
POST /{team_slug}/subscribe
  → Throttle::per_minute(10).bucket("subscribe")
  → Validate<Subscribe>
  → create/update subscriber + pending subscription
  → SubscriberVerification { subscription_id }.start().unique(...)
  → email signed verification link
  → user clicks → subscription.verified_at = now
  → redirect to status page with flash
```

- Verification links expire in 24 hours.
- Unsubscribe uses a signed URL and is idempotent.
- SMS subscriptions require phone verification post-beta.
- Every email includes a one-click unsubscribe header and a visible link.

### 8.5 Status page read path

```text
GET /{team_slug}
  → IdentifyTenant (public mode)
  → load snapshot from cache (key includes version)
  → on miss: query services + active incidents + recent history, build snapshot, cache
  → render Jinja view
  → set ETag/Cache-Control
  → browser subscribes to public channel/SSE
```

Cache invalidation:

- `IncidentUpdated` / `ServiceStatusChanged` listener bumps `status_page_snapshots.version` and forgets the cache key.
- The public handler never queries `incident_updates` directly on a cache hit.
- Snapshot payload includes only public fields; internal notes never enter it.

### 8.6 Search and “similar incidents”

```rust
let results = Incident::search(terms)
    .hybrid()
    .weights(1.0, 2.0)
    .filter(Incident::team_id.eq(team.id))
    .filter(Incident::status.eq(IncidentStatus::Resolved))
    .paginate(20)
    .await?;
```

- Keyword search first; hybrid behind a flag.
- `indexed()` excludes unresolved incidents and anything with `visibility = internal`.
- “Similar incidents” uses `.semantic()` with a minimum similarity threshold, then filters by team.
- The embedder is a service (`Embeddings`) registered with `app.search().embed_with`; it calls OpenAI (or a local model later) and is swappable in tests.
- Search results show why they matched: shared services, similar title, same error signature.

---

## 9. Frontend plan

### 9.1 Public page

- `resources/views/status_page.html`, `incident.html`, `history.html`.
- Jinja layouts/components; automatic escaping.
- One small JS entry for live updates; no framework required.
- Inline critical CSS; defer the rest.
- Accessibility: semantic headings, status announcements via `aria-live`, color contrast, reduced motion.
- SEO: server-rendered HTML, canonical URLs, Open Graph tags, RSS/Atom feed.
- Error pages: friendly, cached, and still show last known status.

### 9.2 Responder console

Pages:

- `Dashboard` — active incident, service health, recent activity.
- `Incidents/Index` — filters, search, live updates.
- `Incidents/Show` — timeline, update composer, affected services, subscribers, similar incidents.
- `Incidents/Postmortem` — editor, review, publish.
- `Services/Index` — status and ordering.
- `StatusPage/Edit` — branding, services, preview.
- `Subscribers/Index` — counts, delivery health, exports.
- `Audit/Index` — filterable log.
- `Settings/Team` — members, roles, API tokens, features.

Patterns:

- Inertia forms with server validation; no duplicate validation rules in TypeScript.
- Deferred props for delivery stats and audit counts.
- Live props for incident list and active incident.
- Loading skeletons, optimistic filters, no optimistic incident writes.
- Feature flags shared through `HandleInertiaRequests`; UI hides disabled features, server still enforces with `RequireFeature`.

### 9.3 Design system

- Tailwind CSS v4.
- A small component set: Button, Badge, Card, Timeline, Dialog, Toast, EmptyState.
- Status colors are semantic tokens, not raw hex, so branding can override accent without breaking status meaning.
- Dark mode post-beta.

---

## 10. Security and compliance

### 10.1 Application security

- CSRF protection on all web routes (framework default).
- Session cookies encrypted; `SESSION_SECURE_COOKIE=true` in production; `SameSite=Lax`.
- Password hashing with Bcrypt; rate-limited login and subscribe endpoints.
- Policies on every mutating route; tenant checks in queries.
- API tokens hashed at rest; scoped to a team; revocable.
- Signed URLs for unsubscribe, verification, and workflow resumes; expiry and single-purpose tokens.
- Markdown sanitized server-side; no `safe` filter on user content.
- CSP, HSTS, `X-Content-Type-Options`, `Referrer-Policy`; no inline scripts except a nonce.
- File uploads: type/size limits, random object keys, private bucket, signed downloads.
- `APP_DEBUG=false` in production; trusted proxies configured; host allowlist.
- Dependency audit (`cargo audit`, `npm audit`) in CI.
- Secrets in environment variables, never in `.env` committed.

### 10.2 Tenant isolation

- Every table with tenant data has `team_id`.
- A reusable test helper creates two teams and asserts every route returns 404/403 across the boundary.
- Public snapshot queries filter by `status_page.team_id` and only include public fields.
- Search queries always filter by team.
- Workflow and job context includes tenant; logs are queryable by tenant.
- Admin/internal endpoints require an explicit admin policy, not just authentication.

### 10.3 Data protection

- Subscriber email is required for delivery; phone is optional and stored encrypted (`Encrypted<String>`) where supported.
- Delivery payloads contain only the minimum needed; no internal notes.
- Audit events are append-only; retention configurable.
- Workflow `purge_when_finished` for workflows that handle sensitive payloads.
- Backups encrypted at rest; restore drill quarterly.
- GDPR: export and delete subscriber data; documented subprocessors (Resend, Telnyx, Cloud, Sentry).
- Incident data retention: default 2 years; configurable per team post-beta.

### 10.4 Compliance posture for beta

- No HIPAA/PCI data.
- No SAML/SCIM until post-GA.
- Design partners sign a beta agreement with clear availability targets.
- Publish a security page with architecture, subprocessors, and disclosure contact.

---

## 11. Testing strategy

### 11.1 Test pyramid

| Layer | What | Tools |
| --- | --- | --- |
| Domain unit | State transitions, recipient segmentation, idempotency keys, Markdown sanitization | `#[laravel::test]` without `Application` where possible |
| Feature/HTTP | Full middleware/routing/handler stack, tenant isolation, auth, validation, redirects | `#[laravel::test]` with `Application`, `refresh_database` |
| Workflow | Run to completion, sleeps, waits, resumes, timeouts, duplicate starts, failure hooks | Memory workflow store, fakes, time travel |
| Jobs/queues | Dispatch, retries, batches, failed jobs, debounce | `queue::fake`, job tests |
| Integrations | Resend, Telnyx, Slack, embeddings, webhooks | `client::fake`, `mail::fake`, `sms::fake`, service swaps |
| Frontend | Types, lint, formatting, component behavior, critical E2E | `npm run check`, `types:check`, Playwright |
| Load | Status page spike, fan-out, search | k6/vegeta against release build |
| Chaos | Worker kill mid-workflow, provider 500s, DB failover, clock travel | Staging scripts |

### 11.2 Required tests before beta

- Guests cannot access the responder console.
- A responder from Team A cannot read or mutate Team B’s incident, even with a valid ID.
- Incident status transitions reject invalid moves.
- Publishing an update creates exactly one delivery per subscribed channel.
- Replaying the same webhook does not create a duplicate update or delivery.
- Killing a worker between workflow steps resumes at the next step without re-running the completed step’s external effect.
- A duplicate workflow start with the same unique key returns the existing run.
- A postmortem approval link cannot resume a different run.
- Unsubscribe is idempotent and works after the subscriber is deleted (or explains why not).
- Search never returns another team’s incident or an unpublished postmortem.
- Rate limits return 429 with a retry hint.
- Public page renders without JavaScript and includes the current status.
- Cache invalidation updates the public page within one second of a published update.

### 11.3 Test data and environments

- `.env.testing` uses an isolated Postgres database per test via `refresh_database`.
- In-memory cache, session, feature, workflow stores; `QUEUE_CONNECTION=sync`; mail/SMS log; broadcasting discard.
- Factories for teams, users, services, incidents, subscribers.
- A `two_teams()` helper for isolation tests.
- A `frozen_incident()` helper for deterministic timelines.
- No production data in tests. Ever.

### 11.4 CI gates

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run check
npm run types:check
npm run build
cargo build --release
```

Plus:

- Migration check against a fresh Postgres.
- `cargo audit` / `npm audit`.
- Playwright smoke test on the public page and incident update flow.
- Preview deploy per PR on Laravel Cloud.
- Load test on a schedule, not every PR.

---

## 12. Delivery plan

### 12.1 Staffing assumptions

- 2 product engineers comfortable with Rust or willing to ramp (one senior).
- 1 frontend engineer/designer.
- 0.5 SRE/platform.
- Product/design partner support shared.
- Coding agents for parallel implementation, test writing, and docs.
- If only one engineer: stretch to 16–18 weeks; do not compress scope.

### 12.2 Milestones

| Milestone | Week | Deliverable | Exit criteria |
| --- | ---: | --- | --- |
| **M0 — Fit report** | 1 | Phase 0 spike complete | Weighted gate score ≥80%; no unresolved Sev-1 |
| **M1 — Internal alpha** | 4 | Auth, teams, services, incidents, public page, CI | We can run our own status page |
| **M2 — Comms beta** | 7 | Subscribers, email/SMS, fan-out, workflows, realtime | 1k subscribers notified in <60s; no duplicates |
| **M3 — Design partner beta** | 10 | Postmortems, search, flags, audit, hardening | 3 partners onboarded; 99.9% delivery |
| **M4 — GA decision** | 12 | Retro, cost report, risk review | Go/no-go with evidence |

### 12.3 Week-by-week

**Week 0 — Alignment**

- Confirm beachhead and 3 design partners.
- Define baseline metrics and instrumentation.
- Trademark/domain check for “Siren”.
- Set up repo, CI, Laravel Cloud preview environment.
- Rust onboarding for the team; read the bundled docs and skills.

**Week 1 — Phase 0 spike**

- Execute [`docs/phase-0-spike.md`](phase-0-spike.md).
- Produce the Framework Fit Report with numbers and screenshots.
- Go/no-go meeting.

**Weeks 2–3 — Foundation**

- Scaffold app, migrations, models, policies, auth, teams, memberships.
- Services and status pages.
- Incident CRUD and state machine.
- Public page with snapshot cache and ETag.
- Design system shell.
- CI: fmt, clippy, test, npm check, release build.

**Week 4 — Internal alpha**

- Dogfood our own status page.
- Audit events for incident changes.
- Basic email via Resend.
- First load test on the public page.
- Internal retro; fix top 5 DX issues.

**Weeks 5–6 — Incident comms**

- Subscribers, double opt-in, unsubscribe.
- Fan-out workflow + delivery jobs + idempotency.
- Resend webhooks for delivery status.
- Slack notification (single channel first).
- SMS behind flag (Telnyx).
- Queue dashboards/alerts.

**Week 7 — Lifecycle and realtime**

- Incident lifecycle workflow with inbox/nudges.
- Postmortem grace period and approval workflow.
- Inertia live props + public SSE/Reverb channel.
- Presence channel spike.
- Chaos test: kill worker mid-workflow.

**Week 8 — Memory and rollout**

- Postmortem editor, review, publish.
- Search: keyword first, hybrid behind flag, pgvector + embedder.
- Feature flags and shared props.
- Audit UI and CSV export.
- “Similar incidents” panel.

**Week 9 — Hardening**

- Load tests: 1k/5k rps public page, 10k fan-out, 100 concurrent responders.
- Security review: tenant isolation, CSRF, rate limits, signed URLs, CSP.
- Backup/restore drill.
- Runbooks and on-call rotation for the beta.
- Cost report v1.

**Week 10 — Design partner beta**

- Onboard 3 partners; import their services and historical incidents.
- Weekly feedback loop; instrument activation and time-to-first-incident.
- Fix top usability issues.
- Publish beta status page and changelog.

**Week 11 — Iterate**

- Address churn risks; improve onboarding.
- Tune search relevance and notification timing.
- Cost and performance tuning.
- Framework upgrade if a new 0.x lands; measure effort.

**Week 12 — GA decision**

- Review metrics against gates.
- Decide: GA, extend beta, narrow scope, or port.
- Write the public “why we built on Laravel Rust” engineering post (optional).

### 12.4 Definition of done for a feature

- Handler + validation + policy + tests.
- Migration (forward-only) with index review.
- Audit event where applicable.
- Feature flag if user-visible and risky.
- Logs/traces with useful fields.
- Docs/AGENTS.md updated if conventions changed.
- `cargo fmt`, `clippy`, `test`, `npm run check` pass.
- Preview deploy reviewed.

---

## 13. Metrics and economics

### 13.1 Product metrics

| Metric | Beta target |
| --- | --- |
| Design partners onboarded | 3 |
| Status pages live | 10 |
| Incidents declared | 50 |
| Subscribers | 5,000 |
| Time to first published incident | <10 minutes |
| Weekly active responders | 15 |
| Postmortem completion rate | >70% of resolved incidents |
| Subscriber churn | <5%/month |

### 13.2 Reliability metrics

| Metric | Target |
| --- | --- |
| Public page availability | 99.95% |
| Public page p95 TTFB (cache hit) | <100 ms |
| Public page p99 | <300 ms |
| Update → email delivered p95 | <60 s |
| Update → SMS delivered p95 | <30 s |
| Notification duplicate rate | <0.01% |
| Workflow success rate | >99.9% |
| Cross-tenant data leaks | 0 |
| Queue oldest job age p95 | <60 s |
| Deploy time | <10 min |
| Rollback time | <5 min |

### 13.3 Engineering metrics

| Metric | Target |
| --- | --- |
| Cold CI build | <10 min |
| Incremental local build | <60 s |
| Test suite | <5 min |
| New CRUD resource (model + policy + handler + tests) | <1 day |
| Agent PRs merged with tests passing | >70% |
| Framework workaround time | <15% of sprint capacity |
| 0.x upgrade effort | <2 days |

### 13.4 Cost model

Do not trust a single number. Model the drivers:

```text
Monthly cost =
  web instances × hours × memory × $/GB-hour
  + worker instances × hours × memory × $/GB-hour
  + Postgres (CPU/RAM/storage/IOPS)
  + Valkey/Redis
  + SQS/Cloud queue requests
  + Reverb connections/messages
  + object storage + egress
  + email/SMS provider
  + embeddings
  + observability
  + CI minutes
  + engineer time
```

Illustrative comparison, to be replaced by Phase 0 measurements:

| Driver | Laravel Rust expectation | Laravel PHP expectation |
| --- | --- | --- |
| Web memory per instance | ~16–64 MB | ~128–256 MB |
| Peak throughput per instance | High (vendor: 1,774 req/s) | Lower (vendor: 97 req/s) |
| Scale-to-zero wake | ~154 ms (vendor) | ~712 ms (vendor) |
| Build cost | Higher (Rust compile) | Lower |
| Runtime cost at spike | Lower | Higher |
| Engineer time | Higher ramp, lower debugging | Lower ramp, more runtime tuning |

**The trade:** pay in compile time and ramp-up; save in runtime, overprovisioning, and 3 a.m. correctness bugs. Phase 0 measures whether the trade is real for our workload.

### 13.5 Pricing hypothesis (post-beta)

- **Free:** 1 status page, 100 subscribers, 1 incident/month.
- **Team ($49/mo):** 3 status pages, 1,000 subscribers, unlimited incidents, email + Slack.
- **Business ($199/mo):** 10 status pages, 10,000 subscribers, SMS, hybrid search, audit export, custom domain.
- **Agency ($499/mo):** 50 client pages, white-label, consolidated billing.
- Usage add-ons: SMS, extra subscribers, AI credits.

Validate with design partners; do not build billing in MVP.

---

## 14. Risks and mitigations

| Risk | Likelihood | Impact | Mitigation | Trigger |
| --- | --- | --- | --- | --- |
| Beta API churn breaks us | High | Medium | Pin exact `laravel-rust` version, commit `Cargo.lock`, read bundled docs, upgrade every 2 weeks, keep framework calls in adapters | >2 days per upgrade |
| Compile times kill velocity | Medium | High | Shared Cargo build cache, `debug = "line-tables-only"`, minimal features, CI cache, cloud agents, release builds only in CI | Incremental >2 min or CI >15 min |
| Workflow step semantics differ from expectations | Medium | High | Phase 0 kill/restart tests; idempotency keys on every external effect; never rely on a step as a transaction | Any duplicate external effect |
| No SMTP / deliverability issues | Medium | Medium | Resend with SPF/DKIM/DMARC; SES failover; monitor bounces/complaints | Bounce >2% or inbox placement <95% |
| Reverb only local in docs | Medium | Medium | Use Cloud managed Reverb; SSE fallback for public page; ask vendor about self-hosting | Cloud Reverb unavailable or too expensive |
| Database queue throughput at 10k fan-out | Medium | Medium | Phase 0 benchmark; move to Redis/SQS; batch and debounce | Enqueue >30 s or oldest job >5 min |
| Search quality/cost | Medium | Medium | Start keyword-only; hybrid behind flag; measure relevance and embedding cost | Cost >$X/mo or irrelevant results |
| Tenant isolation bug | Low | Critical | Policies, explicit filters, two-team test helper, security review, audit | Any cross-tenant read |
| Rust hiring/ramp | Medium | Medium | Pairing, agents, keep domain code simple, hire one senior Rust engineer | Onboarding >3 weeks |
| Framework bug blocks a core flow | Low | High | Upstream issue, minimal patch, feature flag off, fallback to PHP for that flow | No fix within 2 weeks |
| Cloud/vendor lock-in | Medium | Medium | Single binary runs on any Linux; Postgres/S3/Redis are standard; document exit plan | Cost or reliability unacceptable |
| Scope creep into monitoring/on-call | High | Medium | Explicit non-goals; design partner feedback logged, not built | Any sprint spent on non-goals |
| Design partners don’t convert | Medium | High | Weekly interviews, usage instrumentation, pricing test at week 8 | <2 partners active by week 10 |

### 14.1 Framework-specific guardrails

- **Pin and track:** `laravel-rust = "=0.x.y"`; Dependabot/renovate PRs reviewed weekly; keep a `FRAMEWORK_CHANGELOG.md`.
- **Isolate:** framework types never leak into `src/domain/`; domain functions take plain Rust types and repository traits.
- **Document:** every workaround gets a short note with the upstream issue link and removal condition.
- **Test the upgrade:** a dedicated `tests/framework_contract.rs` covers route registration, model queries, policies, workflow start/step, queue dispatch, Inertia props, and validation errors.
- **Timebox:** if a framework gap blocks a core flow for >2 days, implement a temporary adapter and open an upstream issue; do not fork the framework.
- **Vendor relationship:** join the beta channel, report bugs with reproductions, ask for the production Reverb/SMTP roadmap.

---

## 15. Exit and portability

The plan is intentionally reversible.

### 15.1 What stays portable

- Postgres schema and data.
- React/TypeScript frontend (Inertia adapter is replaceable with a small API client).
- Domain rules in `src/domain/` (pure Rust, no Laravel types).
- Provider integrations behind traits (`EmailSender`, `SmsSender`, `Embedder`, `SearchEngine`).
- Deployment on any Linux container/VM; S3-compatible storage; standard Postgres/Redis.

### 15.2 What is framework-specific

- `src/app.rs` bootstrap.
- `#[model]`, `create!`, `update!`, typed columns.
- `#[workflow]`, `run.step`, `run.wait_for`.
- `#[policy]`, `Authenticatable`, guards.
- Inertia middleware and `inertia::render`.
- `#[command]`, `#[schedule::tasks]`.
- Framework table macros.

### 15.3 Exit options

| Option | Effort | When |
| --- | --- | --- |
| Stay on Laravel Rust, pin version, wait for fixes | Low | Most issues |
| Narrow to public read path on Laravel Rust; move console to Laravel PHP | 3–5 engineer-weeks | Realtime/workflow gaps, but runtime economics still win |
| Port whole app to Laravel PHP | 6–10 engineer-weeks | Beta churn or velocity unacceptable |
| Port to Axum + SQLx + Askama/Leptos | 10–14 engineer-weeks | Framework abandoned or fundamentally unsuitable |

### 15.4 Exit triggers

- Two consecutive 0.x upgrades each cost >5 engineer-days.
- A core flow (incident update, fan-out, auth) is blocked >2 weeks with no upstream fix.
- Actual cost per 1M public views is not at least 2x better than the PHP baseline.
- Cross-tenant or workflow-correctness bug traced to the framework with no fix.
- Hiring/onboarding remains >4 weeks after two hires.

---

## 16. Open questions

These are answered in Phase 0, not by opinion.

1. **Build economics:** What are cold CI and incremental build times with our real feature set (`s3`, `redis`, `sqs`, `reverb`, `opentelemetry`, `search`)?
2. **Runtime:** Does the vendor benchmark hold for a cached status page and a 10k fan-out on Laravel Cloud?
3. **Workflow semantics:** Under worker kill/restart and duplicate webhooks, are external effects exactly-once, or do we need idempotency keys everywhere? (Assume the latter until proven.)
4. **Queue throughput:** Database vs Redis vs SQS at 10k–50k deliveries; what is the oldest-job latency?
5. **Reverb:** Is managed Reverb available in all regions/plans? Can we self-host Reverb in production? Is SSE sufficient for the public page?
6. **Search:** pgvector performance at 100k incidents; embedding cost; relevance of hybrid search; does `database` engine meet latency targets?
7. **Email:** Resend deliverability and webhooks; SES failover; is the lack of SMTP a real constraint?
8. **Cloud:** Does Laravel Cloud support Rust builds, managed queues, Reverb, scheduler, and scale-to-zero at beta? What are the limits?
9. **Support:** What is the beta support channel/SLA? How often do 0.x releases land? What is the deprecation policy?
10. **Security:** Has the framework had a security review? What is the dependency policy? How are advisories published?
11. **Agents:** How well do the bundled skills work with our agent stack (Amp/Cursor/Devin/OpenCode)? What is the agent PR acceptance rate?
12. **Talent:** Can we hire or ramp Rust engineers in our market? What does a 2-week onboarding produce?

---

## Appendix A — Framework facts that shaped the plan

| Fact | Implication |
| --- | --- |
| Rust 1.99+, Node LTS, Git required | Week 0 environment setup; CI image pinned |
| `laravel new example-app --rust` | Fast scaffold; choose Rust at prompt or `--rust` |
| Default Postgres; SQLite/MySQL via Cargo features | Use Postgres in dev/prod; SQLite only for unit tests if needed |
| `laravel dev` runs server + queue + Vite | One command for local development |
| Single release binary with migrations compiled in | Deploy binary + `public/`, `resources/views/`, `storage/` |
| `/up` health route | Load balancer health check |
| `SERVER_SHUTDOWN_TIMEOUT` default 20s | Keep below platform kill grace period |
| 8,192 default max connections | Tune for long-lived SSE connections |
| Shared Cargo build cache in `.cargo/config.toml` | Keeps multiple apps/worktrees from duplicating `target/` |
| `debug = "line-tables-only"` for dev | Faster links, smaller builds |
| Migrations are forward-only, compiled into binary | No rollback; write forward migrations |
| App library must be named `app` | Imports start with `app::`; rename project only in `[package]` |
| Models derive `Clone`, `Debug`, `Serialize` | Don’t re-derive; control JSON with field attributes |
| `#[default]` for DB-default columns | Omit values in `create!` and get DB value back |
| `PasswordHash`/`RememberToken` don’t serialize | Compiler prevents leaking secrets |
| Policies are compile-time checked | `user.authorize(PostmortemPolicy::approve, &postmortem)` |
| Workflows run on existing queue workers | No extra infrastructure; need delayed jobs |
| Workflow steps checkpoint results | Safe across deploys/restarts; external effects need idempotency |
| `run.wait_for` + signed resume URLs | Postmortem approval without a bespoke table |
| Workflows support inboxes | Multiple updates/approvals over time |
| `start().unique(...)` | Duplicate form/webhook protection |
| Queue drivers: database, redis, sqs, cloud, sync, discard | Start database; move to SQS/Cloud for scale |
| `queue::bulk`, batches, debounce | Fan-out and search sync |
| Mail: Resend, SES, log, failover; no SMTP | Choose Resend for MVP; plan deliverability |
| SMS: Telnyx only | Abstract sender; SMS behind flag |
| Search engines: database, Meilisearch, Typesense, Turbopuffer, discard | Start database; hybrid later |
| `database` semantic search needs pgvector/MariaDB 11.7+ | Add vector column and HNSW index |
| `SEARCH_QUEUE=true` for production | Debounce and row locks in shared cache |
| Feature flags stored in DB, `memory` in tests | Migration + `feature::table!()` |
| Inertia v3, React/TS/Tailwind/Vite Plus by default | Internal console without API |
| Views use Jinja/MiniJinja | Public page can be server-rendered |
| SSE via `EventStream` | Fallback for public live updates |
| Reverb local server behind `reverb` feature | Production via Cloud managed Reverb |
| OpenTelemetry feature | Traces for HTTP, SQL, queues, workflows |
| `AGENTS.md`, `CLAUDE.md`, 7 skills, bundled docs | Agent-assisted development |
| Beta 0.x may break APIs/config | Pin, test, budget upgrades |

---

## Appendix B — Target repository layout

```text
siren/                               # repository root
├── Cargo.toml
├── build.rs
├── .cargo/config.toml
├── .env.example
├── AGENTS.md
├── CLAUDE.md
├── .agents/skills/                  # from scaffold; extend with Siren conventions
├── database/
│   ├── migrations/
│   └── seeders/
├── src/
│   ├── app.rs
│   ├── main.rs
│   ├── lib.rs
│   ├── testing.rs
│   ├── config/
│   │   ├── database.rs
│   │   ├── cors.rs
│   │   ├── services.rs
│   │   ├── search.rs
│   │   └── mail.rs
│   ├── domain/                      # pure Rust: state machines, segmentation, idempotency
│   │   ├── incident.rs
│   │   ├── subscription.rs
│   │   └── delivery.rs
│   ├── routes/
│   │   ├── web.rs
│   │   ├── api.rs
│   │   └── channels.rs
│   ├── http/
│   │   ├── handlers/
│   │   │   ├── status_pages.rs
│   │   │   ├── incidents.rs
│   │   │   ├── updates.rs
│   │   │   ├── subscribers.rs
│   │   │   ├── services.rs
│   │   │   ├── postmortems.rs
│   │   │   ├── audit.rs
│   │   │   └── webhooks.rs
│   │   ├── middleware/
│   │   │   ├── identify_tenant.rs
│   │   │   ├── handle_inertia_requests.rs
│   │   │   └── security_headers.rs
│   │   └── guards/
│   │       └── api_tokens.rs
│   ├── models/
│   │   ├── team.rs
│   │   ├── user.rs
│   │   ├── membership.rs
│   │   ├── service.rs
│   │   ├── status_page.rs
│   │   ├── incident.rs
│   │   ├── incident_update.rs
│   │   ├── subscriber.rs
│   │   ├── subscription.rs
│   │   ├── delivery.rs
│   │   ├── postmortem.rs
│   │   └── audit_event.rs
│   ├── policies/
│   ├── jobs/
│   │   ├── deliver_notification.rs
│   │   ├── sync_search_index.rs
│   │   └── export_audit_log.rs
│   ├── workflows/
│   │   ├── incident_lifecycle.rs
│   │   ├── incident_update_fanout.rs
│   │   └── subscriber_verification.rs
│   ├── events/
│   ├── listeners/
│   ├── features.rs
│   ├── services/
│   │   ├── email.rs
│   │   ├── sms.rs
│   │   ├── slack.rs
│   │   ├── embeddings.rs
│   │   └── search.rs
│   └── console/
│       ├── mod.rs
│       ├── prune_deliveries.rs
│       └── replay_deliveries.rs
├── resources/
│   ├── js/
│   │   ├── app.tsx
│   │   ├── pages/
│   │   └── components/
│   ├── views/
│   │   ├── app.html
│   │   ├── status_page.html
│   │   ├── incident.html
│   │   ├── history.html
│   │   └── mail/
│   ├── css/app.css
│   └── images/
├── tests/
│   ├── auth.rs
│   ├── authorization.rs
│   ├── incidents.rs
│   ├── status_page.rs
│   ├── subscribers.rs
│   ├── workflows.rs
│   ├── search.rs
│   └── framework_contract.rs
├── docs/
│   ├── project-plan.md
│   ├── framework-assessment.md
│   ├── phase-0-spike.md
│   ├── runbooks/
│   └── adr/
└── public/
```

**Rule:** `src/domain/` must not import `laravel::*`. Adapters in `src/http`, `src/jobs`, `src/workflows`, `src/models` may. This keeps the exit path real.

---

## Appendix C — Commands we will use

```bash
# Install toolchain (macOS/Linux)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Laravel CLI
curl -fsSL https://laravel.com/install.sh | sh

# Scaffold
laravel new siren
cd siren
# choose Rust, or: laravel new siren --rust

# Local database (example: Postgres via DBngin/Postgres.app)
# .env
# DB_CONNECTION=postgres
# DATABASE_URL=postgres://postgres@127.0.0.1/siren

laravel migrate
laravel dev

# Local realtime (after enabling the `reverb` feature)
laravel reverb:start

# Commands
laravel route:list
laravel list
laravel inspire
laravel queue:work
laravel schedule:run

# Verification
cargo test
cargo fmt
cargo clippy --all-targets
npm run types:check
npm run check

# Production build
npm run build
cargo build --release
# SSR: npm run build:ssr && node bootstrap/ssr/app.js

# Production
./target/release/siren migrate --force
./target/release/siren
./target/release/siren queue:work
* * * * * cd /path/to/siren && ./target/release/siren schedule:run >> /dev/null 2>&1

# Search
laravel search:index
laravel search:import Incident
laravel search:import Postmortem
```

---

## Appendix D — Decision log

| Date | Decision | Reason | Revisit |
| --- | --- | --- | --- |
| 2026-12-01 | Use Laravel Rust for a time-boxed pilot | Workload matches framework strengths; batteries reduce scope | After Phase 0 |
| 2026-12-01 | Postgres + pgvector as primary datastore | Typed models, transactions, search, Cloud managed | GA |
| 2026-12-01 | Public page server-rendered, console Inertia | Burst/SEO for public; SPA DX for internal | GA |
| 2026-12-01 | Resend for email, Telnyx for SMS | No SMTP; Telnyx is the built-in SMS sender | GA |
| 2026-12-01 | Database queue for MVP, SQS/Cloud for scale | Simplicity first; benchmark before migrating | Phase 0 |
| 2026-12-01 | One status page per team in MVP | Reduce tenancy/UI complexity | Post-beta |
| 2026-12-01 | No billing in MVP | Manual invoicing for design partners | Post-beta |
