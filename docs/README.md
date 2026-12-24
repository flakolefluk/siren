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
| [`mvp-checklist.md`](mvp-checklist.md) | Live MVP build tracker |
| [`release-notes.md`](release-notes.md) | Tagged release notes, highlights, verification, and limitations |
| [`07-verification-log.md`](07-verification-log.md) | Per-loop verification record |
| [`08-current-state.md`](08-current-state.md) | Current handoff, resume checklist, next loop candidates, gotchas |
| [`09-session-performance.md`](09-session-performance.md) | Context budget and session hygiene for loops |
| [`19-verification-index.md`](19-verification-index.md) | Loop-to-line index |

## Two ways to run this plan

- **Internal first (recommended):** build Siren for our own services, dogfood it for 4 weeks, then invite three design partners. Lower risk, same framework evidence.
- **Product first:** go straight to a design-partner beta with the scope in the project plan. Faster learning, more support burden.

Both paths use the same Phase 0 gates. The only difference is who sees the first incident.

## The one-paragraph version

Build **Siren**: a multi-tenant status page and incident communications product. Public pages are server-rendered and cached for burst traffic; the internal responder console is Inertia + React. Incidents are state machines backed by typed models; every update fans out to email/SMS/Slack through queued jobs; a durable workflow nags responders for updates, waits for postmortem approval, and survives deploys. Past incidents are searchable by keyword and meaning. A one-week Phase 0 spike validates build times, throughput, workflow semantics under crash, fan-out, realtime, search, deployment, and upgrade cost before we commit.

## Current status

Siren is live at the repository root (see [`README.md`](../README.md)) and
dogfoods on Stratus:

- Public status page at `/` for the default team (and `/{team}` for explicit teams), cached with ETag/304
- Typed incident state machine, services/groups, responder console, postmortems + attachments, audit CSV/retention, feature flags
- Durable subscriber fan-out, incident lifecycle, and verification workflows with idempotent delivery rows
- Email delivery (log default; Resend/SES configurable) and SMS behind a feature flag (log/Telnyx)
- Reverb public + private channels, Inertia live props, and public SSE fallback
- pgvector keyword/semantic/hybrid search + similar incidents
- Auth: session login, registration, verification/password reset, social login, memberships, policies, bearer API tokens, rate limiting
- **111 passing Rust tests**; frontend typecheck/lint/build checks in CI; public status page SSE/polling browser harness
- Stratus production deployment and PR previews + comments verified (PR #5, deployment 27)

Modest MVP validation on Stratus completed in loop 9 (10k pgvector search,
10k managed-queue fan-out, and 50/100/250 RPS HTTPS public-page runs with
ETag/304). Loop 10 added the OpenCode Go embedder (`text-embedding-3-small`)
and live relevance evaluation (keyword 0.55, semantic 1.00, hybrid 1.00
recall@3). Loop 11 fixed the Resend transport to send the stable per-delivery
`Idempotency-Key` as the HTTP key and live-verified it against Resend (two
attempts → one delivered email). What is still open: larger dedicated-host
scale runs (100k search, sustained 1k/5k RPS); the SQS/Cloud queue comparison
is deferred post-MVP (owner decision 2026-12-23). See
[`docs/08-current-state.md`](08-current-state.md) for the live candidate list
and [`mvp-checklist.md`](mvp-checklist.md) for MVP status.

## Working name

“Siren” is a working name only. Trademark and domain checks are a Week 0 task.

## Status

- Framework: Laravel Rust `0.4.0` (beta)
- Decision: **Conditional Go** for the Siren pilot
- Phase 0 report: [`phase-0-report.md`](phase-0-report.md)
- Next action: pick one unblocked candidate in [`docs/08-current-state.md`](08-current-state.md) and run a loop (`scripts/ralph.sh`)
