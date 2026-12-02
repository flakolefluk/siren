# Laravel Rust — Framework Assessment

> Research date: 2026-12-01
> Docs version: `0.x` (beta)
> Method: read the documentation index and 60+ pages, including installation, development, lifecycle, routing, handlers, validation, models, relationships, migrations, queries, queues, workflows, tasks, scheduling, broadcasting, websockets, Inertia, views, templates, authentication, authorization, social login, mail, notifications, SMS, search, feature flags, caching, filesystem, sessions, Redis, testing, deployment, logging, tracing, console, packages, and configuration. Local copies are in `research/docs/`.

---

## 1. Executive summary

Laravel Rust is not “Laravel with a Rust syntax layer.” It is a full-stack framework built on **Axum + Tokio**, with **SQLx** for the database, that ports Laravel’s conventions and batteries into idiomatic Rust:

- Typed models and compile-time-checked queries.
- Routing, middleware, validation, sessions, CSRF, auth, policies.
- Queues, job batches, durable workflows, scheduling, events/listeners.
- Inertia v3 (React/Vue/Svelte), Jinja views, SSR.
- Broadcasting over Reverb/Pusher protocol, Inertia live props, SSE.
- Full-text and hybrid/semantic search.
- Feature flags with per-scope values.
- Mail (Resend/SES), SMS (Telnyx), Slack notifications.
- A parallel, full-stack testing harness with fakes and time travel.
- Agent instructions, seven focused skills, and version-matched docs bundled in the crate.

The framework is **opinionated and batteries-included**, but it does not hide the runtime. You still write async Rust, use `Result`, and think about ownership. The value is that the “boring” 60% of a SaaS — auth, queues, validation, policies, testing, admin UI — is already there.

**Assessment:** A strong fit for a workload that simultaneously needs burst economics, durable workflows, typed correctness, realtime, and a full-stack console. A poor fit for a team that wants a stable 1.0 API, a large hiring pool, or a purely minimal runtime.

---

## 2. Mental model

| Laravel PHP concept | Laravel Rust equivalent | Notes |
| --- | --- | --- |
| `bootstrap/app.php`, service providers | `src/app.rs` `configure()` + `#[singleton]`/`#[bind]` | Providers register routes, middleware, commands, config |
| `routes/web.php`, `routes/api.php` | `src/routes/web.rs`, `api.rs`, `channels.rs` | `web` has session/CSRF/Inertia; `api` is stateless |
| Controllers | `src/http/handlers/*` async functions | Arguments are extractors |
| Form Requests | `#[laravel::input]` + `#[validate]` structs; `Valid<T>` | Authorization + validation on the struct |
| Eloquent models | `#[model]` structs + typed columns | `Post::query().filter(Post::votes.gt(100))` |
| Migrations | `database/migrations/*.rs` | Forward-only; compiled into the binary |
| Policies / Gate | `#[policy]` impls + `user.authorize(...)` | Compile-time-checked method references |
| Artisan commands | `#[command("...")]` fns | Clap-derived args; discovered automatically |
| Scheduler | `#[schedule::tasks]` in `src/console/mod.rs` | One cron entry: `schedule:run` |
| Jobs | `#[derive(Queueable)]` + `#[job]` impl | Struct + async `handle` |
| Horizon / queue workers | `queue:work` | Database, Redis, SQS, Cloud, sync, discard |
| Events/listeners | `#[derive(Event)]`, `#[listener]` | Discovered automatically |
| Blade | Jinja/MiniJinja `.html` views | Layouts, components, escaping |
| Inertia | `inertia::render("Page", props! {...})` | React/Vue/Svelte; SSR |
| Broadcasting / Echo | `#[event(broadcast(...))]`, Reverb | Public/private/presence/cache channels |
| `config/*.php` | `src/config/*.rs` + `#[config::section]` | Typed sections; env validation |
| `app()` container | `Inject<T>`, `laravel::resolve`, `Application` | Request-scoped context |
| `Log` facade | `tracing` macros | JSON/text; request/job/workflow context |
| PHPUnit/Pest | `#[laravel::test]` | Parallel, isolated DB, fakes, time travel |

The biggest mindset shift: **the compiler is part of the framework’s safety story.** Typed columns, policy method references, validated input structs, and workflow step names are checked before runtime. That is the main reason to prefer this over a dynamic framework for incident state.

---

## 3. Capability ledger

Status legend: **✅ first-party**, **🟡 first-party with a caveat**, **🔧 bring your own**.

| Area | Status | What the docs promise | Siren use |
| --- | --- | --- | --- |
| HTTP/routing | ✅ | Axum-based router, closures/handlers, resource routes, groups, domain routing, CORS, health route | Public pages, console, webhooks, tenant domains |
| Middleware | ✅ | Global, groups, route-level, `#[middleware]` functions, trusted proxies | Tenant resolution, security headers, auth, throttling |
| Validation | ✅ | Typed input structs, rules on fields, authorization attributes, structured errors, custom rules, async rules | Incident updates, subscribe forms, API payloads |
| Models | ✅ | `#[model]`, typed columns, enums, JSON, decimals, UUID/ULID, encrypted columns, timestamps, scopes, chunking | Incident/service/subscriber/delivery models |
| Relationships | ✅ | Has one/many, belongs to, many-to-many, has-one-of-many, has-many-through, polymorphic, eager loading | Teams → incidents, incidents → updates/services, subscribers → subscriptions |
| Migrations | ✅ | Schema builder, framework table macros, forward-only, compiled into binary | All tables |
| Queries | ✅ | Fluent builder, joins, aggregates, subqueries, pagination, raw SQLx access | Dashboards, history, delivery stats |
| Auth | ✅ | Session guard, remember me, password reset, email verification, request guards, social login | Responder login, API tokens |
| Authorization | ✅ | `#[policy]`, compile-time-checked abilities, `Access` responses, guest policies, `before` | Tenant and incident permissions |
| Queues | ✅ | Database/Redis/SQS/Cloud/sync/discard, retries, backoff, timeout, batches, chains, debounce, bulk | Subscriber fan-out, emails/SMS, exports |
| Workflows | ✅ | Durable runs, steps, sleeps, waits, inboxes, signed resume/webhook URLs, unique starts, attributes, purge | Incident lifecycle, postmortem approval, verification |
| Scheduling | ✅ | Fluent schedule, commands/jobs/programs, constraints, overlap prevention, sub-minute | Digests, pruning, SLA reports |
| Events/listeners | ✅ | Derived events, listeners, queued listeners, model events, transactions | Audit log, cache invalidation, broadcasts |
| Broadcasting | 🟡 | Reverb/Pusher protocol, public/private/presence/cache channels, client events, Echo | Live incident updates |
| WebSockets | 🟡 | Local Reverb server behind `reverb` feature; production via Cloud managed Reverb | Realtime in dev; Cloud in prod |
| Inertia | ✅ | React/Vue/Svelte, SSR, deferred/lazy/optional/once props, live props, polling, prefetch, history encryption | Responder console |
| Views | ✅ | Jinja/MiniJinja, layouts, components, escaping, fragments, HTMX | Public status page, emails |
| Search | ✅ | Database/Meilisearch/Typesense/Turbopuffer, full-text, semantic, hybrid, pgvector, sync/import | Incident memory |
| Feature flags | ✅ | `#[flag]`, per-user/team scopes, rich values, DB/memory store, middleware, share with frontend | Gradual rollout of AI/SMS/hybrid |
| Mail | 🟡 | Resend, SES (feature), log, failover; **no SMTP transport** | Subscriber email |
| SMS | 🟡 | Telnyx sender, log in dev | SMS notifications |
| Notifications | ✅ | Mail/SMS/Slack channels, custom package channels | Multi-channel fan-out |
| Cache | ✅ | Memory/database/Redis/failover/discard, atomic locks, stale-while-revalidate | Status page snapshots, rate limits |
| Sessions | ✅ | Database/Redis/file/cookie/memory, encryption | Console auth |
| Filesystem | ✅ | Local/public/S3/Cloud, signed URLs, read-through | Postmortem attachments, exports |
| Redis | ✅ | Named connections, cluster, TLS, Valkey-compatible | Cache, locks, sessions, queues |
| Rate limiting | ✅ | Token bucket, per-user/IP, global, multiple limits, buckets | Login, subscribe, API |
| Testing | ✅ | `#[laravel::test]`, parallel isolated DB, fakes, time travel, workflow tests, console tests | Everything |
| Console | ✅ | `#[command]`, Clap args, discovery, prompts, progress | Ops commands |
| Package dev | ✅ | Service providers, config, routes, middleware, views, assets, migrations, commands, tests | Internal packages later |
| Deployment | ✅ | Single binary, compiled migrations, `/up`, graceful shutdown, connection limit, Cloud | Laravel Cloud |
| Logging/tracing | ✅ | `tracing`, JSON logs, request/job/workflow context, OpenTelemetry, Sentry | Observability |
| Agent tooling | ✅ | `AGENTS.md`, `CLAUDE.md`, 7 skills, bundled docs | Small team + agents |

---

## 4. Deep notes

### 4.1 Bootstrap and lifecycle

- `src/app.rs` defines `configure()`; `src/main.rs` calls `app::configure().run()`.
- Startup order: config → providers register → application registers (`with_services`, `with_routing`, `with_middleware`, `with_auth`, etc.) → validation → boot.
- Boot happens once; services are lazy and shared.
- Request path: kernel → global middleware → router → route group middleware → route middleware → handler → response → middleware in reverse → error rendering → log.
- Errors/panics in a handler become responses; one failing request does not take down the server.
- Tests use `src/testing.rs` and the same `configure()` path, so tests exercise the shipped app.

**Implication:** We can put tenant resolution, security headers, and Inertia sharing in the same middleware path in tests and production.

### 4.2 Routing and handlers

- Routes dispatch to async handlers; handler arguments are extractors.
- Model binding: `pub async fn show(post: Post)` resolves `/posts/{post}`; 404 if missing.
- `Valid<T>` and `Request` read the body; only one, and it must be last.
- `Query<T>` for lenient query strings; `Params<T>` for route params; `Inject<T>` for services; `Section<T>` for config.
- Resource routes: `resource!(posts)` maps index/create/store/show/edit/update/destroy.
- Route groups: prefix, middleware, domain, head metadata.
- Route URLs are generated from handler identities: `route!(posts::show, &post)`.
- `#[debug_handler]` gives better compile errors for invalid extractor order.
- CORS and health route are built in.
- Domain routing supports `{account}.example.com`, directly useful for tenant/custom domains.

**Implication:** Incident routes and public tenant routes fit the idiomatic model; no custom router.

### 4.3 Models, database, migrations

- Models are structs with `#[model]`; fields map to columns; nullable = `Option<T>`; DB defaults = `#[default]`.
- Types: integers, floats, `Decimal`, `bool`, `String`, `Vec<u8>`, `Timestamp`, civil dates/times, `Uuid`/`Ulid`, IP addresses, JSON, enums, `Vector`, `Encrypted<T>`, `PasswordHash`, `RememberToken`.
- Table/column/key/route-key conventions with overrides.
- `create!`/`update!` macros; fill structs; required columns; create related models together; find-or-create; bulk insert; replicate.
- Typed columns: `Post::votes.gt(100)`, `Post::published_at.is_not_null()`, `order_by(Post::published_at.desc())`.
- Relationships: has one/many, belongs to, belongs to many, has-one-of-many, has-many-through, filtered, polymorphic, join-row models, eager loading, aggregates.
- Route model binding; custom key; nested models.
- Migrations are forward-only; no `down`; compiled into the binary; framework table macros.
- Postgres/MySQL/MariaDB/SQLite via Cargo features; SQLx underneath; connection pools, read/write connections, transactions, raw SQLx access.

**Implication:** Incident state and tenant IDs are typed; a schema mismatch fails the build. Forward-only migrations require discipline but match production-safe practice.

### 4.4 Validation

- Input structs with `#[laravel::input(fills = Model)]` and `#[validate(...)]`.
- `#[validate(authenticated)]`, `#[validate(anyone)]` for authorization.
- Rules: required, max_length, email, numeric bounds, dates, formats, presence, database unique/exists, passwords, current password, files, contains/distinct, custom, async.
- `Valid<T>` aborts before the handler; web gets redirect + errors, JSON gets 422.
- `Query<T>` drops bad optional filters rather than failing.
- Errors and old input available to Inertia/views.
- Multiple forms on one page via error bags.
- Custom messages/labels; custom rules.

**Implication:** Incident update and subscribe forms get consistent server-side validation without duplicating rules in React.

### 4.5 Authentication and authorization

- `User` derives `Authenticatable`; `PasswordHash` and `RememberToken` intentionally don’t serialize.
- Session guard registered in `src/app.rs`; `model::Users<User>` provider.
- `#[laravel::auth::page(login/home/reset_password/verification_notice/verify_email)]` tells the framework where core pages live.
- Login attempt regenerates session, supports remember, rehashes on Bcrypt rounds change, returns validation errors.
- Rate-limit login with `ValidRequest<Login>` + `rate_limit::check/hit/clear`.
- Social login: Google, GitHub, Microsoft; state in session; callback `/auth/{provider}/callback`; account linking; enterprise GitHub/Microsoft tenants.
- Request guards for bearer tokens; hash tokens at rest.
- Authorization: `#[policy]` impl; methods are abilities; `user.authorize(Policy::method, &model)`; `can` returns bool.
- `Access::allow/deny/deny_as_not_found/deny_with_status`; `before` for admins; async policies; guest policies with `Option<&User>`.

**Implication:** Tenant/role checks are compile-time checked. Postmortem approval can require both a signed token and an authenticated policy check.

### 4.6 Queues

- Jobs are structs deriving `Queueable` + `#[job]` impl with async `handle`.
- Drivers: database, Redis, SQS, Cloud, sync, discard.
- Options: queue, tries, backoff list, timeout, retry_for, max_errors, debounce_for/max_wait, name, fail_when_missing_models.
- Dispatch inside a transaction waits for commit; rollback discards.
- `dispatch_sync` runs immediately; `queue::bulk` batches pushes; job batches with callbacks; chains.
- Job middleware; releasing/deleting/failing; failed hooks; failed jobs table; `JobFailed`/`JobProcessed` events.
- Worker options, concurrency, restart, pause, count.
- Testing: `queue::fake`, job tests, chain/batch tests.

**Implication:** Fan-out is a first-class pattern. We still need idempotency keys because a step/job can retry after a provider timeout.

### 4.7 Workflows

- `#[workflow]` on an impl; struct fields are input; `handle(self, &Run)`.
- Runs execute as queued jobs on existing workers; no extra infrastructure.
- `run.step(name, future)` executes once, persists result, replays on later advances.
- `run.sleep`/`sleep_until` suspend; delayed queue job resumes; no worker held.
- `run.wait_for::<T>(token)` suspends until `workflow::resume`; timeout returns `Option<T>`.
- `run.inbox_for::<T>(token)` receives multiple messages in order; 1,000-read limit.
- Typed `Token<T>`; signed `resume_url`/`webhook_url`; custom responses with `Resume<T>`.
- `start().unique(key)` prevents duplicate runs; `claim(token)` buffers early resumes.
- Attributes for searchable metadata; `workflow:list/show` commands; prune; purge sensitive data.
- Rules: stable `name`, IDs not models for mutable rows, unique step names, deterministic branching inside steps.
- Testing: memory store, fake starts, run in test, test waits/resumes.

**Implication:** The incident lifecycle and postmortem approval are a natural fit, but **workflow steps are not distributed transactions**. The docs are explicit: if a worker crashes after a step completes external work but before the result is recorded, the step runs again. Use `workflow::current_step().key()` (run ID + step name) as an idempotency key for payments, emails, and webhooks.

### 4.8 Scheduling, events, tasks

- `#[schedule::tasks]` in `src/console/mod.rs`; callbacks, commands, programs, queued jobs; constraints, timezones, overlap prevention, one-runner, sub-minute, hooks, events.
- One cron entry runs `schedule:run` every minute; Cloud can run it for you.
- Events: `#[derive(Event)]`, `#[listener]`; auto-discovery; queued listeners; model events; transaction-aware dispatch.
- Tasks: `try_join!`, `join!`, `select!`, `map` with concurrency limit, `timeout`, `sleep`, `background`, `spawn_blocking`, ticks.
- Ticks are periodic work with lifecycle control.

**Implication:** Use tasks for concurrent dashboard queries and background webhooks; use queues for durable work; use workflows for multi-day state.

### 4.9 Inertia, views, templates

- Inertia v3 with React/Vue/Svelte; middleware `HandleInertiaRequests`; root view; shared props; deferred/lazy/optional/once props; prefetch; polling; live props; history encryption; SSR; testing assertions.
- Live props: `.live(inertia::on(&Event))` or `on_channel`; client transport; throttle; broadcast new values; caution about payload visibility.
- Views: Jinja/MiniJinja `.html`; layouts/components; auto-escaping; `safe` filter; data structs; shared data; fragments; HTMX.
- Templates: expressions, conditionals, loops, filters, macros, Vite assets, URLs, CSRF, validation errors, session, `js` filter.
- Head metadata: titles, meta, Open Graph, canonical, etc.

**Implication:** Public page can be a fast server-rendered view; the console can be a SPA without an API. This is a rare combination in Rust frameworks.

### 4.10 Broadcasting, WebSockets, SSE

- Broadcasting connections: Reverb, log, discard.
- Events declare channels: `#[event(broadcast(private = "orders.{order_id}"))]`.
- Public/private/presence/cache channels; client events; channel authorization in `src/routes/channels.rs`.
- Reverb implements the Pusher protocol; Echo/pusher-js work without custom adapters.
- Local Reverb is behind the `reverb` Cargo feature; start with `laravel reverb:start`.
- Production: docs point to Laravel Cloud managed Reverb, not self-hosted Reverb.
- Broadcasts go through the queue by default; can publish immediately.
- SSE: `EventStream::channel` sends `text/event-stream` updates; closes on shutdown so browsers reconnect.

**Implication:** Use managed Reverb in production and SSE as a fallback/low-complexity public path. Budget for the Cloud dependency or ask about self-hosting.

### 4.11 Search

- `#[model(searchable)]`, `#[search]`, `#[search(full_text)]`, `#[search(filterable)]`, `#[search(sortable)]`, weights.
- `Post::search(terms).filter(...).order_by(...).paginate(...)`.
- Engines: database (LIKE/full-text), Meilisearch, Typesense, Turbopuffer, discard.
- `search:index`, `search:delete-index`, `search:import`, `search:flush`, `search:sync`, `search::without_syncing`.
- Sync after `create!`/`update!`/`delete`/`destroy` post-commit; `SEARCH_QUEUE=true` for queued, debounced syncs with row locks.
- Semantic: `#[model(searchable(embedding(dimensions = 1536)))]`; `embed_with` callback; pgvector on Postgres; `semantic()`, `min_similarity`, `hybrid()`, `weights`.
- Custom engines.

**Implication:** Start keyword-only on the database engine; add pgvector + embeddings behind a flag. This avoids Elasticsearch on day one.

### 4.12 Feature flags

- `#[flag] fn name(scope) -> bool` or `-> Option<T>` for rich values; async supported.
- Stored per scope (`User`, `Team`, guest, application-wide) in database or memory.
- `features().active(flag)`, `.value(flag)`, `.all()`.
- `RequireFeature` middleware; `ShareFeatures` for templates; Inertia shared props; eager loading.
- Flags generated as unit structs; misspelling is a compile error.
- `feature::table!()` migration.

**Implication:** AI, SMS, hybrid search, custom domains, and UI experiments can ship dark and roll out by team.

### 4.13 Mail, SMS, notifications

- Mail: mailables, views, plain text, layouts/components, preview, recipients, queue/background, attachments, inline images, tracing, custom transport, testing.
- Transports: Resend (no feature), SES (feature), log, failover. **No SMTP transport out of the box.**
- SMS: Telnyx; log in dev; named senders; queue; testing.
- Notifications: `#[notification]` impl with `mail`, `sms`, `slack`; notifiables implement `ReceivesMail`/`ReceivesSms`/`ReceivesSlack`; custom package channels.
- Slack: messages, blocks, buttons, routing, interactions.

**Implication:** Resend for MVP; SES failover; Telnyx for SMS. Deliverability is a product risk, not a framework risk.

### 4.14 Cache, sessions, filesystem, Redis

- Cache: memory/database/redis/failover/discard; `remember`, stale-while-revalidate, counters, locks (including cross-process), memoization; `cache:prune`.
- Sessions: database default; Redis/file/cookie/memory; encryption; SameSite/secure; active devices; automatic cleanup.
- Filesystem: local/public/s3/Cloud; disks; public URLs; temporary URLs; metadata; streaming; copy/move; uploads; read-through migration; testing fakes.
- Redis: named connections, TLS, Unix socket, cluster, Valkey-compatible; separate cache DB.

**Implication:** Status page snapshots in cache, rate limits in Redis/database, attachments in S3/Cloud, sessions in database/Redis.

### 4.15 Testing

- `#[laravel::test]`; no-arg tests are unit tests; `Application` gives a fresh app; async tests can return `Result`.
- `src/testing.rs` configures test env; `for_testing`; `.env.testing`; `refresh_database`; isolated DB per test; parallel by default; `cargo nextest`.
- Test client: headers, input, files, cookies/sessions, acting as user, redirects, status/redirect/header/download/content/validation assertions, raw response, fluent JSON.
- Inertia/view/head/error assertions.
- Database: refresh, seed, assertions.
- Fakes: broadcasting, events, features, storage, HTTP client, mail, notifications, processes, queues, SMS.
- Service swapping (`app.swap`, `swap_as`).
- Time travel (`travel`, `travel_to`, `freeze_time`, etc.).
- Testing without requests; console commands.

**Implication:** Workflow and tenant-isolation tests are practical, not an afterthought.

### 4.16 Operations

- Deployment: release binary, `npm run build`, `public/` + `resources/views/` + `storage/` next to binary; `APP_BASE_PATH`; `SERVER_HOST/PORT`; graceful shutdown; trusted proxies; `/up`; 8,192 max connections; migrations `--force`; queue worker; cron; Cloud.
- Logging: `tracing`; stderr/stdout/daily; text/JSON; request/job/workflow context; Sentry.
- Tracing: OpenTelemetry feature; OTLP endpoint; sampling; spans for HTTP, commands, jobs, schedules, ticks, background, workflows/steps, HTTP client, SQL, transactions, cache, Redis.
- Console: `#[command]`, Clap, discovery, prompts, progress, signals, background work, testing.
- Packages: service providers, config, routes, middleware, views, assets, migrations, commands, errors, logging, boot checks, testing.
- Configuration: `.env`, typed sections, env validation with aggregated errors, `laravel::config()`, `Section<T>`, debug mode, base path, test config.

**Implication:** A small team can operate this without a platform team, provided we invest in dashboards and runbooks.

### 4.17 Agent tooling

- Every new app includes `AGENTS.md`, `CLAUDE.md`, and `.agents/skills/` with seven skills:
  - `writing-laravel-rust-apps`
  - `database-and-models`
  - `validation-and-input`
  - `auth-and-authorization`
  - `queues-and-workflows`
  - `testing-laravel-rust-apps`
  - `inertia-frontend`
- The crate bundles the exact Markdown docs for the `Cargo.lock` version; `docs-path.sh` prints the path.
- Docs recommend cloud agents for parallel work because Rust builds are heavy.

**Implication:** The agent tooling is a real velocity lever, but it also means we must review generated code for domain correctness, not just compilation.

---

## 5. Beta constraints and gaps

These are the things that could bite us. They are not reasons to reject the framework; they are reasons to run Phase 0.

| Constraint | Detail | Mitigation |
| --- | --- | --- |
| **0.x beta** | Docs explicitly say releases before 1.0 may include breaking API/config changes | Pin exact version, commit lockfile, upgrade every 2 weeks, contract tests, adapters |
| **No SMTP transport** | Mail supports Resend, SES, log, failover only | Resend for MVP; SES failover; test deliverability |
| **SMS is Telnyx-only** | One built-in sender | Abstract `SmsSender`; SMS behind flag |
| **Reverb local-only** | Docs describe `reverb:start` as local; production points to Cloud managed Reverb | Use Cloud managed Reverb; SSE fallback; ask about self-hosting |
| **No billing** | Nothing in the docs | Stripe service; manual invoicing for beta |
| **No synthetic monitoring / on-call** | Out of scope | Integrate later; do not build |
| **No built-in APM** | OTLP/Sentry integration, not a full APM product | Grafana/Sentry dashboards |
| **Compile times** | Rust compiles dependencies; docs add a shared build cache and trimmed debug info | CI cache, shared cache, minimal features, cloud agents |
| **App library named `app`** | Imports start with `app::`; rename only the package | Follow convention |
| **Forward-only migrations** | No `down`/rollback | Forward migrations, backups, staging |
| **Workflow steps are not transactions** | External side effects can duplicate on retry | Idempotency keys everywhere |
| **SQS FIFO has no delays** | Workflow sleeps need delayed jobs | Use database/Redis/SQS standard queues |
| **Inbox read limit** | 1,000 reads per run | Design loops with bounded iterations |
| **Search sync is best-effort** | Search failure doesn’t fail the DB write | `SEARCH_QUEUE=true`, monitor, `search:import` |
| **Smaller ecosystem** | Fewer packages/answers than PHP/Node | Budget for custom integrations; use standard crates |
| **Hiring** | Rust talent is scarcer | Senior Rust anchor + agents + simple domain code |

---

## 6. What surprised us

1. **Workflows are first-party and mature-looking.** Sleeps, waits, inboxes, signed resume URLs, unique starts, attributes, purge, and CLI inspection are more than “delayed jobs.” This is the strongest differentiator for Siren.
2. **Feature flags are first-party.** Persistent per-scope values, rich values, middleware, template/Inertia sharing. Most frameworks leave this to a SaaS.
3. **Search includes hybrid/semantic.** A single `Searchable` API over database, Meilisearch, Typesense, and Turbopuffer, with pgvector support, is unusually complete.
4. **You are not forced into a SPA.** Jinja views + HTMX are first-class, while Inertia is available for the console.
5. **Reverb is positioned as local-only.** This is the biggest operational caveat for realtime. Cloud managed Reverb is the documented production path.
6. **Mail has no SMTP.** A deliberate choice that pushes teams to API providers. It simplifies deliverability but adds a vendor dependency.
7. **The agent story is not marketing fluff.** `AGENTS.md`, seven skills, and version-matched docs inside the crate are concrete and useful for a small team.
8. **Testing is genuinely parallel and isolated.** `refresh_database` per test + in-memory defaults + fakes + time travel is a strong foundation for workflow-heavy code.
9. **The docs are unusually candid about tradeoffs.** Build cache, debug info, forward-only migrations, workflow rules, and “memory store never in production” are all called out.
10. **Domain routing supports wildcard tenants.** `{account}.example.com` makes custom domains a routing concern, not a rewrite.

---

## 7. Questions for the Laravel team

1. What is the release cadence and deprecation policy for 0.x? When is 1.0?
2. Is self-hosting Reverb in production supported, or is Cloud managed Reverb the only supported path?
3. What is the roadmap for an SMTP transport? Is a custom transport the intended answer?
4. Are there plans for first-party billing/subscriptions, or is Stripe integration always bring-your-own?
5. What are the supported limits for Laravel Cloud Rust apps: build minutes, binary size, memory, concurrency, scale-to-zero, managed queues, Reverb, scheduler?
6. What is the support/SLA for beta users? Is there a private channel for bugs?
7. How are security advisories published? Is there a dependency audit policy?
8. What is the intended pattern for multi-tenant isolation? Context + policies + explicit filters, or something more?
9. How do workflow steps behave under a worker crash between the external effect and the checkpoint? The docs say the step re-runs; `workflow::current_step().key()` is the intended idempotency key. We need to verify the key is stable across retries in practice.
10. What is the recommended production queue for 10k+ fan-out: database, Redis, SQS, or Cloud?
11. How stable are the ORM macros and typed columns across 0.x?
12. Are there reference applications or production case studies beyond the docs?

---

## 8. Source map

Primary pages read (public URLs):

- Getting started: [Installation](https://laravel.com/rust/docs/installation), [Development](https://laravel.com/rust/docs/development), [Configuration](https://laravel.com/rust/docs/configuration), [Directory Structure](https://laravel.com/rust/docs/structure), [The Prelude](https://laravel.com/rust/docs/prelude), [Deployment](https://laravel.com/rust/docs/deployment)
- Architecture: [Request Lifecycle](https://laravel.com/rust/docs/lifecycle), [Service Container](https://laravel.com/rust/docs/container), [The Context](https://laravel.com/rust/docs/context)
- Basics: [Routing](https://laravel.com/rust/docs/routing), [Handlers](https://laravel.com/rust/docs/handlers), [Middleware](https://laravel.com/rust/docs/middleware), [Requests](https://laravel.com/rust/docs/requests), [Validation](https://laravel.com/rust/docs/validation), [Responses](https://laravel.com/rust/docs/responses), [URLs](https://laravel.com/rust/docs/urls), [Session](https://laravel.com/rust/docs/session), [Cookies](https://laravel.com/rust/docs/cookies), [CSRF](https://laravel.com/rust/docs/csrf), [Errors](https://laravel.com/rust/docs/errors), [Logging](https://laravel.com/rust/docs/logging), [Tracing](https://laravel.com/rust/docs/tracing)
- Frontend: [Inertia](https://laravel.com/rust/docs/inertia), [Views](https://laravel.com/rust/docs/views), [Templates](https://laravel.com/rust/docs/templates), [Head](https://laravel.com/rust/docs/head)
- Digging deeper: [Broadcasting](https://laravel.com/rust/docs/broadcasting), [Cache](https://laravel.com/rust/docs/cache), [Tasks](https://laravel.com/rust/docs/tasks), [Console](https://laravel.com/rust/docs/console), [Events](https://laravel.com/rust/docs/events), [Feature Flags](https://laravel.com/rust/docs/feature-flags), [Filesystem](https://laravel.com/rust/docs/filesystem), [HTTP Client](https://laravel.com/rust/docs/http-client), [Packages](https://laravel.com/rust/docs/packages), [Processes](https://laravel.com/rust/docs/processes), [Queues](https://laravel.com/rust/docs/queues), [Rate Limiting](https://laravel.com/rust/docs/rate-limiting), [Scheduling](https://laravel.com/rust/docs/scheduling), [WebSockets](https://laravel.com/rust/docs/websockets), [Workflows](https://laravel.com/rust/docs/workflows)
- Database: [Database](https://laravel.com/rust/docs/database), [Queries](https://laravel.com/rust/docs/queries), [Pagination](https://laravel.com/rust/docs/pagination), [Schema](https://laravel.com/rust/docs/schema), [Migrations](https://laravel.com/rust/docs/migrations), [Seeding](https://laravel.com/rust/docs/seeding), [Redis](https://laravel.com/rust/docs/redis)
- Models: [Models](https://laravel.com/rust/docs/models), [Relationships](https://laravel.com/rust/docs/model-relationships), [Factories](https://laravel.com/rust/docs/factories), [Search](https://laravel.com/rust/docs/search)
- Security: [Authentication](https://laravel.com/rust/docs/authentication), [Authorization](https://laravel.com/rust/docs/authorization), [Verification](https://laravel.com/rust/docs/verification), [Encryption](https://laravel.com/rust/docs/encryption), [Hashing](https://laravel.com/rust/docs/hashing), [Passwords](https://laravel.com/rust/docs/passwords), [Social Login](https://laravel.com/rust/docs/social-login)
- Communication: [Mail](https://laravel.com/rust/docs/mail), [Notifications](https://laravel.com/rust/docs/notifications), [Slack](https://laravel.com/rust/docs/slack), [SMS](https://laravel.com/rust/docs/sms)
- Utilities: [Dates and Time](https://laravel.com/rust/docs/time), [Lottery](https://laravel.com/rust/docs/lottery), [Strings](https://laravel.com/rust/docs/strings)
- Testing: [Testing](https://laravel.com/rust/docs/testing)
- Marketing/benchmarks: [Laravel Rust](https://laravel.com/rust)

Note: benchmark figures in this assessment are **vendor-published and unverified**. The homepage states they were measured on Laravel Cloud, with throughput as the busiest 10-second window with zero failed requests during a 20-minute ramp, latency/memory at a steady 50 req/s, and wake time as the median restore across nine regions. Phase 0 must reproduce the subset that matters to Siren.
