# ADR-0001: Adopt Laravel Rust for the Siren Pilot

- **Status:** Proposed — accepted only if Phase 0 gates pass
- **Date:** 2026-12-01
- **Decision owners:** Engineering lead, Product lead, SRE lead
- **Related:** [`project-plan.md`](../project-plan.md), [`framework-assessment.md`](../framework-assessment.md), [`phase-0-spike.md`](../phase-0-spike.md)

---

## Context

We are planning **Siren**, a multi-tenant status page and incident communications product. The workload has four unusual properties:

1. **Extreme burstiness.** Public status pages are idle most of the time and then receive orders of magnitude more traffic during an incident.
2. **Long-running coordination.** Incident lifecycles, subscriber fan-out, and postmortem approvals span hours to weeks and must survive deploys and worker restarts.
3. **Correctness under stress.** Incident state transitions, tenant isolation, and notification idempotency are exactly where bugs are most expensive.
4. **Small team.** We need batteries — auth, queues, validation, policies, testing, admin UI — without a large platform team.

Laravel Rust was released in beta on 2026-12-01. It combines a Rust/Axum/Tokio runtime with Laravel’s conventions and first-party features: typed models, policies, queues, durable workflows, scheduling, Inertia, views, broadcasting, search, feature flags, mail/SMS/notifications, testing, and observability.

We need a decision that is **reversible** and **evidence-based**, not a bet-the-company framework migration.

---

## Decision

**Adopt Laravel Rust for a 12-week, time-boxed Siren pilot, gated by a one-week Phase 0 validation spike.**

The pilot is justified only if Phase 0 demonstrates:

- Acceptable build and test times with our real feature set.
- Cached status page p95 <100 ms at 1,000 req/s and low memory per instance.
- Workflow steps execute once under worker kill/restart, with idempotent external effects.
- 10,000-subscriber fan-out completes within 60 seconds with zero duplicates.
- Realtime updates propagate in <1 second.
- Deployment, migration, scale-to-zero, and observability work on Laravel Cloud.
- A 0.x upgrade costs less than two engineer-days.
- Tenant isolation and policy checks are enforceable and testable.

If the gates fail, fall back to Laravel PHP or narrow Laravel Rust to the public read path.

---

## Why Laravel Rust

### 1. The workload matches the runtime

Siren’s public page is the canonical scale-to-zero workload: mostly idle, then a spike. The vendor-published benchmarks claim:

- 1,774 req/s vs 97 req/s peak (Laravel Rust vs Laravel PHP)
- 62 ms vs 78 ms median latency
- 16 MB vs 134 MB memory
- 154 ms vs 712 ms median wake from scale-to-zero

We do not accept these numbers on faith. We accept that **if they hold even partially**, the economics of offering unlimited public viewers and aggressive scale-to-zero improve materially. Phase 0 measures the subset that matters.

### 2. Durable workflows remove a class of glue code

The incident lifecycle is a multi-day state machine:

- Notify responders.
- Nudge if no update in 30 minutes.
- Wait for resolution.
- Sleep 24 hours.
- Create a postmortem draft.
- Wait for approval (signed resume URL).
- Publish or escalate.

In a typical stack, this becomes cron jobs, status columns, sweep queries, and idempotency checks. Laravel Rust’s `#[workflow]`, `run.step`, `run.sleep`, `run.wait_for`, inboxes, unique starts, and signed resume URLs express it as one async function with checkpointed steps.

### 3. Compile-time correctness for incident state

Incident status, impact, channel, and tenant IDs are typed. Queries compare typed columns. Policies are referenced by method, so a misspelled ability or wrong model type fails the build. This is not a substitute for tests, but it shrinks the class of bugs that reach production.

### 4. Batteries reduce scope

A small team would otherwise spend months on auth, policies, validation, queues, scheduling, mail, testing, and an admin UI. Laravel Rust provides all of these with Laravel conventions, plus Inertia for a SPA console without an API.

### 5. Agent-native development

The scaffold includes `AGENTS.md`, `CLAUDE.md`, seven focused skills, and version-matched Markdown docs inside the crate. For a small team using coding agents, this is a concrete velocity advantage — and a reason to keep domain code simple and well-tested.

---

## Consequences

### Positive

- Lower runtime cost per public view and per idle status page.
- Durable incident workflows without bespoke state machinery.
- Typed models and policies reduce tenant/state bugs.
- One binary, one migration set, one test suite, one deploy.
- Inertia console without maintaining a separate API.
- Built-in search, feature flags, realtime, mail/SMS/Slack, observability.
- Strong testing story for workflows and tenant isolation.
- Agent tooling supports parallel feature work.

### Negative

- Beta API churn; upgrades will cost time.
- Rust ramp-up for engineers who have not shipped Rust.
- Compile times and disk usage; CI and local build cache are mandatory.
- No SMTP; Resend/SES vendor dependency.
- SMS is Telnyx-only.
- Production WebSockets depend on Laravel Cloud’s managed Reverb.
- Smaller ecosystem and hiring pool than PHP/Node.
- Workflow steps are not distributed transactions; idempotency is our responsibility.

### Neutral

- We will keep domain logic in `src/domain/` free of Laravel types, so the exit path stays real.
- We will pin the framework version and run a contract test suite on every upgrade.
- We will not build billing, monitoring, or on-call in the MVP.

---

## Alternatives rejected (for now)

| Alternative | Why not now |
| --- | --- |
| **Laravel PHP** | Mature and lower-risk, but weaker burst economics and compile-time DB/type safety; kept as fallback. |
| **Phoenix/Elixir** | Excellent realtime and Oban workflows, but smaller hiring pool and less batteries-included frontend; close second. |
| **Next.js/Node** | Great frontend DX, but no first-party durable workflows, weaker DB typing, more glue and memory per connection. |
| **Go + templ/HTMX** | Fast and simple runtime, but we would rebuild auth, queues, workflows, testing, and UI plumbing. |
| **Raw Axum + SQLx** | Maximum control, but 3–6 months of undifferentiated platform work. |

---

## Validation plan

Phase 0 is a one-week spike with a written report. It is not a demo; it is a set of falsifiable experiments:

1. Scaffold, build, and measure cold/incremental build times with the real feature set.
2. Benchmark a cached public page at idle, 1k, and 5k req/s.
3. Run a 3-step workflow through 100 worker kill/restart cycles; verify exactly-once external effects with idempotency keys.
4. Fan out 10,000 notifications through database vs Redis/SQS queues; measure enqueue time, delivery p95, duplicates.
5. Test Reverb/SSE realtime with 1,000 concurrent connections.
6. Import 10,000 incidents into pgvector; measure hybrid search latency and relevance.
7. Deploy to Laravel Cloud with migrations, scale-to-zero, logs, and traces.
8. Upgrade one 0.x version and measure effort.
9. Run tenant-isolation and policy tests.
10. Have an agent implement one CRUD resource end-to-end; measure review effort.

Gate: weighted score ≥80%, no Fail on E2/E3/E4/E9, no unresolved Sev-1, and a credible path for any failed gate.

---

## Revisit

- **After Phase 0:** Go/no-go on the full pilot.
- **Every two weeks during beta:** Framework health review (upgrades, workarounds, upstream issues, velocity).
- **Week 12:** GA/extend/narrow/port decision.
- **On any exit trigger:** Two expensive upgrades, a blocked core flow for two weeks, a framework-caused cross-tenant bug, or runtime cost not at least 2x better than the PHP baseline.

---

## References

- [Laravel Rust](https://laravel.com/rust)
- [Installation](https://laravel.com/rust/docs/installation)
- [Development](https://laravel.com/rust/docs/development)
- [Models](https://laravel.com/rust/docs/models)
- [Authorization](https://laravel.com/rust/docs/authorization)
- [Queues](https://laravel.com/rust/docs/queues)
- [Workflows](https://laravel.com/rust/docs/workflows)
- [Inertia](https://laravel.com/rust/docs/inertia)
- [Search](https://laravel.com/rust/docs/search)
- [Feature Flags](https://laravel.com/rust/docs/feature-flags)
- [Testing](https://laravel.com/rust/docs/testing)
- [Deployment](https://laravel.com/rust/docs/deployment)
