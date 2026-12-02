# Phase 0 — Laravel Rust Validation Spike

> **Timebox:** 1 week (5 working days)
>
> **Team:** 2 engineers (one senior Rust), 1 frontend, 0.5 SRE
>
> **Output:** A written Framework Fit Report with numbers, screenshots, and a go/no-go recommendation
>
> **Gate:** Weighted gate score ≥80%, no Fail on E2/E3/E4/E9, and no unresolved Sev-1

---

## 1. Objective

Replace opinions with evidence. We are not building Siren in Phase 0; we are building the smallest vertical slice that can falsify the framework choice.

The spike must answer five questions:

1. **Can we build and iterate fast enough?**
2. **Does the runtime deliver the burst economics we need?**
3. **Do durable workflows behave correctly under crashes and duplicates?**
4. **Can we deploy, observe, and upgrade without a platform team?**
5. **Can the team (plus agents) write idiomatic Laravel Rust quickly?**

If the answer to any of these is no, we either narrow the project or fall back to Laravel PHP.

---

## 2. Non-goals

- Full auth/teams/policies product surface.
- Polished UI.
- Billing, custom domains, SMS production setup.
- Complete search relevance tuning.
- Production hardening.
- Migrating existing data.
- Proving the vendor benchmark in a lab-grade way. We only need to know whether the shape of the claim holds for our workload.

---

## 3. Vertical slice

Build a throwaway app (or a branch) that can:

1. Show a public status page for one team at `/{slug}`.
2. Declare an incident and publish an update from a minimal authenticated console.
3. Notify 10,000 fake subscribers by email (log or Resend test mode).
4. Update the public page in realtime via SSE or Reverb.
5. Run a 3-step durable workflow: notify → sleep 2 minutes → postmortem reminder.
6. Search 10,000 seeded incidents by keyword and meaning.
7. Deploy to a Laravel Cloud preview environment.

Keep the code deliberately small. The point is to measure the framework, not to build Siren.

---

## 4. Schedule

| Day | Focus | Output |
| --- | --- | --- |
| **Mon** | Scaffold, build metrics, deploy skeleton, CI | Build numbers, preview URL |
| **Tue** | Public page + incident update + cache | p95 at idle/1k/5k, cache hit rate |
| **Wed** | Queues + fan-out + workflow crash tests | Fan-out numbers, exactly-once findings |
| **Thu** | Realtime + search + tenant isolation | Latency, relevance, isolation tests |
| **Fri** | Upgrade test, report, go/no-go | Framework Fit Report, decision |

---

## 5. Experiments

### E1 — Build and iteration speed

**Setup**

- Scaffold with `laravel new spike --rust`.
- Enable the real feature set: `database-postgres`, `redis`, `sqs`, `reverb`, `opentelemetry`, `search`, `s3`.
- Add one model, one migration, one handler, one policy, one job, one workflow, one Inertia page.
- Set up CI with Rust caching and a shared build cache.

**Measure**

| Metric | How |
| --- | --- |
| Cold CI build | Clean cache, `cargo build` |
| Incremental local build | Change one handler, rebuild |
| Release build | `cargo build --release` |
| Test suite | `cargo test` |
| Frontend check | `npm run check` |
| Binary size | `ls -lh target/release/spike` |
| Disk after build | `du -sh target ~/.cargo/build/laravel-rust` |

**Pass criteria**

- Cold CI build <10 minutes.
- Incremental local build <60 seconds.
- Test suite <5 minutes.
- Release binary <150 MB.
- No manual workaround required for the feature set.

**Record**

- Exact commands, versions, machine specs, cache hit/miss.
- A screenshot of the CI timing.
- Any feature that forced a dependency or build workaround.

---

### E2 — Public page throughput and memory

**Setup**

- One status page with 10 services and 5 active incidents.
- Snapshot cached with `cache::remember` and an ETag.
- Release build on Laravel Cloud (or a comparable container).
- Load generator: k6 or vegeta.

**Scenarios**

| Scenario | Load | Duration |
| --- | --- | --- |
| Idle | 0 req/s | 5 min |
| Steady | 50 req/s | 10 min |
| Incident | 1,000 req/s | 5 min |
| Spike | 5,000 req/s | 2 min |

**Measure**

- p50/p95/p99 latency.
- Requests per second per instance.
- Error rate.
- RSS per instance.
- CPU per instance.
- Scale-to-zero wake time (if available).
- Cache hit rate.

**Pass criteria**

- p95 <100 ms at 1,000 req/s (cache hit).
- p99 <300 ms.
- Error rate <0.1%.
- RSS <128 MB per instance at 1,000 req/s.
- Wake <300 ms (if measurable).

**Record**

- Vendor benchmark comparison.
- The exact cache headers and CDN behavior.
- Where the bottleneck was (CPU, DB, network, cache).

---

### E3 — Workflow crash and duplicate semantics

**Setup**

- A workflow with three steps:
  1. Write a row with an idempotency key.
  2. Sleep 2 minutes.
  3. Call a fake external endpoint that records requests.
- Start with `unique("spike.workflow.{id}")`.
- Run a worker under a process manager.

**Tests**

1. **Happy path:** run to completion.
2. **Kill between steps:** kill the worker after step 1, restart, verify step 1 is not re-executed and step 3 runs once.
3. **Kill during external call:** kill the worker after the external endpoint receives the request but before the step checkpoint; verify the retry does not duplicate the external effect when the endpoint uses an idempotency key.
4. **Duplicate start:** call `start().unique(...)` twice; verify the second returns the existing run.
5. **Duplicate resume:** call `workflow::resume` twice; verify the second is `NotFound` or does not double-apply.
6. **Deploy mid-run:** deploy a new binary while the workflow sleeps; verify it resumes.

Run 100 iterations of the kill/restart test.

**Pass criteria**

- No step executes twice within a run.
- No duplicate external effect when the provider honors an idempotency key.
- Duplicate start returns the existing run.
- Workflow resumes after deploy.
- Failure is visible in logs and `workflow:show`.

**Record**

- The exact semantics observed, not the docs’ claim.
- Where idempotency keys are required.
- Any surprising replays or state loss.

---

### E4 — Fan-out to 10,000 subscribers

**Setup**

- Seed 10,000 subscribers and 10,000 deliveries.
- Enqueue with `queue::bulk` in batches of 500.
- Compare `database`, `redis`, and (if available) SQS/Cloud queues.
- Worker concurrency: 4, 8, 16.

**Measure**

| Metric | How |
| --- | --- |
| Enqueue time | Time from update to all jobs queued |
| Throughput | Deliveries/second |
| Delivery p95 | Time from enqueue to fake send |
| Oldest job age | Queue depth metric |
| Duplicates | Count unique idempotency keys sent |
| Failure rate | Provider 500s injected at 5% |

**Pass criteria**

- 10,000 jobs enqueued <30 seconds.
- Delivered p95 <60 seconds with 8 workers.
- Zero duplicates.
- Failed jobs retried and visible.
- Queue drains after provider recovers.

**Record**

- The best queue for our workload.
- Worker count/cost to hit p95.
- Database contention during fan-out.

---

### E5 — Realtime

**Setup**

- Public page subscribes to a public channel via SSE or Reverb.
- Console uses an Inertia live prop on a private channel.
- 1,000 concurrent connections (k6 or a small WebSocket client).

**Measure**

- Update → browser visible latency p50/p95.
- Connections per instance.
- Memory per 1,000 connections.
- Reconnect behavior after deploy.
- Channel authorization failures.

**Pass criteria**

- p95 <1 second.
- 1,000 connections on a single instance without errors.
- Reconnect after deploy within 5 seconds.
- Private channel rejects non-members.

**Record**

- SSE vs Reverb tradeoff.
- Cloud managed Reverb limits/pricing if available.
- Fallback behavior if Reverb is unavailable.

---

### E6 — Search

**Setup**

- Seed 10,000 incidents with realistic titles, summaries, and postmortems.
- `SEARCH_ENGINE=database`, keyword first.
- Add pgvector embeddings (1,536 dimensions) with a fake or real embedder.
- Run `search:import`.

**Measure**

- Keyword search p95.
- Hybrid search p95.
- Import time for 10,000 rows.
- Embedding cost (tokens/requests).
- Relevance on 20 hand-labeled queries.
- Cross-tenant leakage.

**Pass criteria**

- Keyword p95 <100 ms.
- Hybrid p95 <300 ms.
- Import <10 minutes.
- Top-3 relevance on at least 15/20 queries.
- Zero cross-tenant results.

**Record**

- Whether the database engine is enough for MVP.
- Embedding provider latency/cost.
- pgvector index size and query plan.

---

### E7 — Deploy, migrate, scale-to-zero, observe

**Setup**

- Laravel Cloud preview environment.
- Build commands: `cargo build --release`, `npm ci && npm run build`.
- Deploy command: `spike migrate --force`.
- Web + worker + scheduler.
- Health check `/up`.
- OTLP traces to Sentry/Grafana.

**Measure**

- Preview deploy time.
- Migration time.
- Cold start / wake time.
- Scale-to-zero behavior after 15 minutes idle.
- Logs include request ID and tenant.
- Traces show HTTP → SQL → job → workflow step.
- Roll-forward deploy with a new migration.

**Pass criteria**

- Deploy <10 minutes.
- Migration <2 minutes.
- Wake <300 ms.
- `/up` returns 200.
- Traces are usable without custom instrumentation.
- A failed deploy can be rolled forward in <5 minutes.

**Record**

- Cloud limits (memory, concurrency, build minutes).
- Missing managed services.
- Cost estimate for the spike.

---

### E8 — Upgrade cost

**Setup**

- Note the installed `0.x` version.
- If a newer `0.x` is available during the week, upgrade.
- If not, simulate by reading the changelog and identifying likely breakpoints.

**Measure**

- Time to upgrade.
- Number of compile errors.
- Number of behavior changes.
- Test failures.
- Docs/skills accuracy.

**Pass criteria**

- Upgrade <2 engineer-days.
- No change to domain logic.
- Test suite catches regressions.
- Bundled docs match the installed version.

**Record**

- A list of breaking changes and workarounds.
- Whether the version-matched docs were sufficient.

---

### E9 — Tenant isolation and authorization

**Setup**

- Two teams, two users, two incidents.
- Policies for view/update/delete.
- Routes for show/update/delete.
- Public page route.
- API token route.

**Tests**

- Team A user cannot read Team B’s incident (404 or 403, consistently).
- Team A user cannot update/delete Team B’s incident.
- Public page exposes only public fields; internal notes never appear.
- API token is team-scoped.
- Search filters by tenant.
- Workflow/job context carries tenant into logs.
- A forged ID in a form is rejected.

**Pass criteria**

- All isolation tests pass.
- No policy bypass through a public route.
- No secret fields in serialized output.

**Record**

- Any framework behavior that made isolation harder.
- The test helper we will reuse in Siren.

---

### E10 — Agent-assisted feature delivery

**Setup**

- Give an agent `AGENTS.md`, the skills, and the bundled docs.
- Ask it to implement one CRUD resource end-to-end: model, migration, policy, validation, handler, Inertia page, tests.
- Review the PR as a team.

**Measure**

- Time to first working PR.
- Compile/test iterations.
- Number of human corrections.
- Test coverage/quality.
- Whether the agent used the bundled docs instead of guessing.

**Pass criteria**

- Working PR in <1 day.
- Tests pass without weakening assertions.
- Human review <2 hours.
- Code follows project conventions.

**Record**

- Prompt/tooling that worked.
- Common agent mistakes.
- Skills/docs gaps to fix in `AGENTS.md`.

---

## 6. Gate scorecard

| # | Experiment | Weight | Pass | Partial | Fail |
| --- | --- | ---: | --- | --- | --- |
| E1 | Build/iteration speed | 15 | All targets | One target missed | Two+ targets missed |
| E2 | Public page throughput | 20 | p95 <100 ms @1k | p95 <200 ms | p95 >200 ms |
| E3 | Workflow correctness | 20 | No duplicates, resumes | Duplicates only with non-idempotent provider | Lost state or double step |
| E4 | Fan-out | 15 | 10k <60 s, zero dupes | 10k <120 s | >120 s or duplicates |
| E5 | Realtime | 5 | p95 <1 s @1k | p95 <2 s | >2 s or unstable |
| E6 | Search | 5 | All targets | Keyword only | Keyword fails |
| E7 | Deploy/observe | 10 | All targets | One missing | Blocked |
| E8 | Upgrade cost | 5 | <2 days | <5 days | >5 days |
| E9 | Tenant isolation | 5 | All pass | One 403/404 inconsistency | Any leak |
| E10 | Agent delivery | 5 | <1 day | <2 days | >2 days or bad tests |

**Decision rule:**

- **Go:** weighted score ≥80%, no Fail on E2/E3/E4/E9, no unresolved Sev-1.
- **Conditional go:** 65–79%, with a written mitigation for each failed experiment and a narrower scope.
- **No-go:** <65%, or Fail on E2/E3/E4/E9, or a framework bug with no workaround.

---

## 7. Framework Fit Report template

```markdown
# Laravel Rust Fit Report

## Verdict
Go / Conditional go / No-go

## Environment
- laravel-rust version:
- Rust version:
- Cloud region/plan:
- Machine/instance:
- Feature set:

## Results
| Experiment | Target | Actual | Pass? | Notes |
| --- | --- | --- | --- | --- |

## Surprises
- ...

## Workarounds
| Issue | Workaround | Upstream link | Removal condition |
| --- | --- | --- | --- |

## Cost estimate
- Web:
- Worker:
- Postgres:
- Redis:
- Queues:
- Reverb:
- Storage:
- Email/SMS:
- Observability:
- CI:
- Total monthly (beta):

## Risks
- ...

## Recommendation
- ...
```

---

## 8. What we do with the result

| Outcome | Action |
| --- | --- |
| **Go** | Start M1 foundation; keep the spike app as a reference and delete it after Week 2 |
| **Conditional go** | Narrow scope (for example, public page only on Laravel Rust; console on Laravel PHP) and re-test the failed gate in 2 weeks |
| **No-go** | Use Laravel PHP for Siren; keep the framework assessment for a future pilot; do not rewrite the product plan |

---

## 9. Spike rules

- **Timebox hard.** One week; no “just one more feature.”
- **Measure, don’t demo.** Every claim needs a number or a reproducible test.
- **Use the real feature set.** A minimal app with only Postgres will not reveal build/ops issues.
- **Assume idempotency is required.** Do not trust “exactly once” for external effects until E3 proves it.
- **Write down workarounds.** Every workaround gets an upstream link and a removal condition.
- **Delete the spike.** The spike is not the product; do not let it become a shadow codebase.
