# Siren

**Status pages and incident communications for teams that can’t afford to be down.**

This document is the project overview and Phase 0 status for Siren, a Laravel Rust (beta) pilot. The application itself lives at the repository root; see [`README.md`](../README.md) for setup and commands.

## Why this project exists

Siren is deliberately chosen to stress the parts of Laravel Rust that matter:

- Public status pages that are idle most of the time and then spike 100x during an incident.
- Multi-day incident lifecycles, subscriber fan-out, and postmortem approvals that need durable workflows.
- Compile-time-checked models and policies for tenant isolation and irreversible incident state changes.
- Real-time updates, hybrid search over past incidents, and feature-flagged rollouts.
- A small team that wants Laravel’s batteries (auth, queues, Inertia, testing, agent skills) without PHP’s runtime economics.

If Laravel Rust can carry Siren, it can carry most of our future product surface. If it can’t, we want to know in one week, not one year.

## Read the plan

| Document | What it covers |
| --- | --- |
| [`project-plan.md`](project-plan.md) | Product thesis, scope, architecture, data model, flows, milestones, metrics, risks |
| [`framework-assessment.md`](framework-assessment.md) | What the Laravel Rust docs actually say, capability ledger, beta constraints, open questions |
| [`adr/0001-adopt-laravel-rust.md`](adr/0001-adopt-laravel-rust.md) | The framework decision record and alternatives |
| [`phase-0-spike.md`](phase-0-spike.md) | The one-week validation spike with pass/fail gates |
| [`phase-0-checklist.md`](phase-0-checklist.md) | Live execution checklist and the evidence collected so far |
| [`phase-0-report.md`](phase-0-report.md) | Phase 0 Fit Report and the Conditional Go verdict |

## Two ways to run this plan

- **Internal first (recommended):** build Siren for our own services, dogfood it for 4 weeks, then invite three design partners. Lower risk, same framework evidence.
- **Product first:** go straight to a design-partner beta with the scope in the project plan. Faster learning, more support burden.

Both paths use the same Phase 0 gates. The only difference is who sees the first incident.

## The one-paragraph version

Build **Siren**: a multi-tenant status page and incident communications product. Public pages are server-rendered and cached for burst traffic; the internal responder console is Inertia + React. Incidents are state machines backed by typed models; every update fans out to email/SMS/Slack through queued jobs; a durable workflow nags responders for updates, waits for postmortem approval, and survives deploys. Past incidents are searchable by keyword and meaning. A one-week Phase 0 spike validates build times, throughput, workflow semantics under crash, fan-out, realtime, search, deployment, and upgrade cost before we commit.

## Spike status

The Phase 0 vertical slice is live at the repository root (see [`README.md`](../README.md)):

- Public status page at `/` for the default team (and `/{team}` for explicit teams)
- Typed incident state machine
- Durable subscriber fan-out workflow
- Durable incident lifecycle workflow with sleeps, postmortem approval, and timeout escalation
- Queued email delivery with idempotent delivery rows
- 10k fan-out: **91.09s** on the database queue; **58.33s / 9.22s / 7.90s** on Redis at concurrency 1 / 4 / 8, 0 failed deliveries
- Reverb: public + private channels verified; **1,000 concurrent subscribers in 1.39s**, 0 failures
- Search: pgvector keyword/semantic/hybrid over 10k incidents (94.6 ms / 23.5 ms / 156.4 ms)
- Auth: session login, login rate limiting, memberships, incident policies, bearer API tokens
- 31 passing tests
- Local release smoke test after snapshot caching: **3,006 req/s**, p95 **23 ms**, p99 **27 ms**, 0 failures, ~56 MB RSS; ETag/304 revalidation enabled
- Release build: **2m 09s**, **62 MB** binary

What is still open: Cloud deploy/benchmark, SQS/Cloud fan-out, real embedding relevance, Inertia live props/SSE, and email verification. See [`phase-0-report.md`](phase-0-report.md).

## Working name

“Siren” is a working name only. Trademark and domain checks are a Week 0 task.

## Status

- Framework: Laravel Rust `0.2.0` (beta, released 2026-12-01)
- Decision: **Conditional Go** for the Siren pilot
- Phase 0 report: [`phase-0-report.md`](phase-0-report.md)
- Next action: close the Cloud/SQS/Resend/real-embedder gates before the design-partner beta
