# Phase 0 — Framework Fit Report

> **Historical snapshot (2026-12-02):** this report reflects the original
> Laravel Rust 0.1.4 Phase 0 spike and its 31-test slice. Siren has since
> upgraded to Laravel Rust 0.4.0 and built out the MVP; see
> [`mvp-checklist.md`](mvp-checklist.md) and
> [`08-current-state.md`](08-current-state.md) for current status.
>
> **Verdict: Conditional Go.**
>
> Laravel Rust clears the local correctness, velocity, realtime, search, and economics gates. Cloud deploy, SQS/Cloud fan-out, real embedding quality, and a `0.x` upgrade remain unverified because they need external accounts or a newer release. Those are pre-beta gates, not reasons to stop the pilot.

- **Date:** 2026-12-02
- **Framework:** `laravel-rust 0.1.4` (beta)
- **Toolchain:** Rust 1.100.1, Laravel CLI 0.3.0, Node 26.12.1
- **Datastores:** Postgres 17 + pgvector, Redis 7
- **Environment:** local macOS arm64 (not Laravel Cloud)
- **App:** repository root
- **Tests:** 31 passing

---

## 1. Results

| # | Experiment | Result | Evidence |
| --- | --- | --- | --- |
| E1 | Build and iteration speed | **Partial** | Incremental dev build **0.23s**; release build **2m09s**; binary **62 MB**; shared Cargo cache reached **5.8 GB** (caused disk pressure). Cold CI build not measured. |
| E2 | Public page throughput | **Done locally** | Cached page: **3,006 req/s**, p95 **23 ms**, p99 **27 ms**, 0 failures at 50 concurrent. At 100 concurrent: 2,780 req/s, p95 66 ms. RSS ~56 MB. ETag + **304** revalidation. Cloud run pending. |
| E3 | Workflow correctness | **Done locally** | Lifecycle sleeps/waits/approval/timeout tests pass. Deterministic `SIGKILL` after an external effect: after the 60s lease the workflow resumed and completed with **one** effect row; key was `{run_id}:record external effect`. Delivery retries send `Idempotency-Key: delivery:{id}` and a double job run sends once. |
| E4 | 10k fan-out | **Done locally** | 10,003 deliveries, 0 failures. Database queue: prepare+enqueue **736 ms**, send **91.09s**. Redis: **642 ms**, send **58.33s / 9.22s / 7.90s** at concurrency 1 / 4 / 8. SQS/Cloud pending. |
| E5 | Realtime | **Done locally** | Public and private channels; real WebSocket client received `IncidentUpdated`; **1,000 subscribers connected in 1.39s**, 0 failures; Reverb RSS **10 MB → 36 MB**. Inertia live props, reconnect, SSE comparison pending. |
| E6 | Search | **Done locally** | pgvector + HNSW on `incidents.embedding`; 10k incidents. Keyword **94.6 ms**, semantic **23.5 ms**, hybrid **156.4 ms**; import 10k in **53.47s**; tenant filter passes. Uses a deterministic bag-of-words embedder, so relevance quality is not validated. |
| E7 | Deploy/observe | **Blocked** | Needs Laravel Cloud credentials for build, migrate, scale-to-zero, managed Reverb/SQS, and OTLP. `/up`, graceful shutdown, and structured logging are wired locally. |
| E8 | Upgrade cost | **Blocked** | No newer `0.1.x` release during the spike. Pin `0.1.4` and run the upgrade check when one lands. |
| E9 | Tenant isolation | **Done locally** | Memberships, session login, login rate limiting (429 on 6th failure), bearer-token API guard, async `IncidentPolicy`. Tests: owner 200, viewer 403, cross-tenant 404, guest redirect, API 200/401/404. Email verification/password reset UI pending. |
| E10 | Agent delivery | **Partial** | The slice was built using the installed `AGENTS.md`, seven skills, and bundled docs. A fresh agent PR benchmark was not run. |

---

## 2. What the framework did well

1. **Workflows are a real differentiator.** `run.step`, sleeps, typed waits, `wait_for`, `unique`, and `current_step().key()` removed an entire class of cron/state-machine code. The deterministic kill-9 probe is the strongest evidence in this spike.
2. **The typed model layer paid off immediately.** Enum columns, typed filters, and compile-time-checked policy methods kept incident state and tenant scoping honest. The compiler caught schema/type mistakes before tests.
3. **The batteries are genuinely batteries.** Auth, sessions, CSRF, validation, policies, queues, mail, SMS, Slack, cache, storage, search, feature flags, scheduling, console, and testing were already there. We did not spend the week rebuilding infrastructure.
4. **Both frontend modes are viable.** Jinja views are enough for a fast public page; Inertia is available for the console without an API. We used views for the public page and kept the console available for later.
5. **Testing is fast and pleasant.** `#[laravel::test]`, isolated databases, fakes, time travel, and workflow assertions made 31 tests cheap to run. The suite is seconds, not minutes.
6. **Realtime and search are first-party.** Reverb + typed events + channel authorization worked end-to-end; pgvector search worked without Elasticsearch.
7. **Agent tooling is concrete.** The bundled version-matched docs and seven skills are a real velocity lever for a small team.

## 3. What hurt

1. **Disk and compile cache are the practical bottleneck.** Rust dependencies and the shared build cache consumed ~6 GB. On a nearly full laptop this stopped the spike twice. The shared cache and trimmed debug info help, but CI/cloud agents are mandatory for comfortable work.
2. **Beta churn is real even without an upgrade.** We pinned `0.1.4`, but the API has rough edges (e.g. channel auth returning 403 when `BROADCAST_CONNECTION=discard`; MySQL/MariaDB DDL caveats). Budget upgrade time.
3. **No SMTP.** Resend/SES only. Fine for the product, but it is a vendor decision.
4. **Reverb is local-only in the docs.** Production WebSockets depend on Laravel Cloud’s managed Reverb.
5. **Workflow steps are not transactions.** The docs are explicit; external effects need idempotency keys. This is manageable, but it must be a code-review rule.
6. **The local embedder is not a real model.** Search latency and pipeline are validated; relevance is not.
7. **Cloud behavior is still unproven.** Scale-to-zero wake, managed queues, managed Reverb, build minutes, and cost must be measured on Laravel Cloud.

---

## 4. Verdict and next gate

**Conditional Go** means:

- Proceed to Phase 1 (internal alpha) on Laravel Rust.
- Keep the public-page and workflow architecture.
- Do **not** invite design partners until these are closed:
  1. Laravel Cloud deploy + E2 at 1k/5k sustained load.
  2. SQS/Cloud fan-out at 10k with concurrency 4/8/16.
  3. Resend delivery + provider-level duplicate suppression.
  4. Real embedding provider + hand-labeled relevance.
  5. One `0.1.x` upgrade with a contract test suite.
  6. Inertia live props + SSE comparison + reconnect after deploy.

If any of the first three fails badly, fall back to Laravel PHP for the console or narrow Laravel Rust to the public read path.

---

## 5. Evidence map

- Plan: [`project-plan.md`](project-plan.md)
- Framework assessment: [`framework-assessment.md`](framework-assessment.md)
- ADR: [`adr/0001-adopt-laravel-rust.md`](adr/0001-adopt-laravel-rust.md)
- Executable checklist: [`phase-0-checklist.md`](phase-0-checklist.md)
- Spike app: [`../`](../)
- Reverb probe: `scripts/reverb-probe.mjs`
- Reverb 1k load: `scripts/reverb-load.mjs`
- Workflow crash probe: `src/workflows/spike_probe.rs`
- Search seed/probe: `src/console/spike.rs`

---

## 6. Closing recommendation

The framework is good enough to build Siren on now, **provided the team treats the beta as a managed dependency**: pin versions, keep the shared cache, isolate framework calls, run the contract suite on every upgrade, and keep the exit path real. The local evidence supports the core thesis: Laravel Rust gives Laravel-shaped velocity with Rust-shaped runtime economics and correctness.
