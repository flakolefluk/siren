# Current state and session handoff

> Snapshot: **2026-12-22** (loop 8). Siren app + Stratus dogfood environment.
> This file is the source of truth for resuming work after a context
> compaction or a machine restart.
>
> **Compaction handoff:** `main` is clean at the loop-8 commit; local `main`
> is ahead of `origin/main` by loops 3–8 (Sentry, contract tests, embedder
> seam/relevance harness, SSE catch-up + runtime Reverb config, status page
> polling fallback, public SSE browser harness). Siren runs **Laravel Rust
> 0.4.0**, with runtime `window.__SIREN_REVERB__` from `REVERB_*` env in the
> Inertia root view. Production on Stratus is deployment 28 (`siren:manual-28`,
> commit `2343833`) at `https://production.apps.49-12-105-22.sslip.io`; `/up`
> 200, `/` 200, `/api/version` → `{"laravel":"0.4.0"}`, managed Reverb enabled
> at `ws.apps.49-12-105-22.sslip.io`. PR #7 preview verified the polling
> fallback (`/status-version` + page polling when SSE is buffered) with CI green
> (Rust + Frontend), then was closed and its preview/branch removed; it is not
> merged, so production does not yet have `/status-version`. Local suite is
> **111** Rust tests; the new browser harness `scripts/status-sse-browser.mjs`
> (`npm run test:status-browser`) passed locally against `127.0.0.1:8019` (fast
> SSE, buffered polling fallback, reconnect catch-up). Disk is tight: host
> ~0.67 GiB free, Docker VM ~0.5 GiB free; keep test binaries clean.
> **Next candidate:** run the MVP validation plan via Stratus (below): a
> temporary dedicated Stratus host (cpx41, ~$0.06/hr, under ~$1 for an 8-hour
> run) for the 100k search, 10k fan-out, and 1k/5k RPS benchmarks; or the
> unblocked real-embedding-provider code seam. No in-flight work.

## Resume checklist

1. Read `AGENTS.md`, this file, and `docs/09-session-performance.md`.
2. `git status -sb` and `git log --oneline -3`; fetch `origin` if needed.
   Check CI: `gh run list --repo flakolefluk/siren --branch main --limit 3`.
3. Check disk: `df -h /`. Check local dependencies: Postgres 17 + pgvector on
   `127.0.0.1:5434`, Redis on `127.0.0.1:6380` (see **Local dev** below).
4. If a loop needs live verification, check Stratus production/preview health
   or run `laravel dev` locally (see **Stratus dogfood**).
5. Pick **one** unblocked candidate from **Next loop candidates**, ship it
   end-to-end, commit, update this file and `docs/07-verification-log.md`,
   and stop after one loop.

## Local dev

`.env` points at Postgres `127.0.0.1:5434` (`siren` database, pgvector) and
Redis `127.0.0.1:6380`. If the containers are missing:

```sh
docker run -d --name siren-pgvector \
  -e POSTGRES_HOST_AUTH_METHOD=trust -e POSTGRES_DB=siren \
  -p 5434:5432 -v siren-pgvector-data:/var/lib/postgresql/data \
  pgvector/pgvector:pg17
docker run -d --name siren-redis -p 6380:6379 redis:7-alpine
```

Then:

```sh
export PATH="$HOME/.cargo/bin:$HOME/.laravel/bin:$PATH"
laravel migrate
laravel db:seed
npm run build
laravel dev        # server + queue worker + Vite
```

Checks (mirror CI):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

`cargo test` needs a reachable Postgres/pgvector database (CI provides one as
a service). Tests refresh the configured test database. Local dev URLs:
`http://127.0.0.1:8000/` (default team status page), `/up`, `/api/version`,
`/login` (`test@example.com` / `password` after seeding), `/app`.

## Stratus dogfood

- **Production:** `https://production.apps.49-12-105-22.sslip.io` — Stratus
  application `siren`, environment `production`, image `siren:manual-28`.
  Push to `main` triggers a production deploy; PRs trigger preview builds.
- **PR previews:** webhook posts a comment on the PR:
  `Stratus preview: https://pr-<n>.apps.49-12-105-22.sslip.io` with
  `Status: building` → `ready` / `failed` and commit SHA. Merging/closing the
  PR deletes the preview and updates the comment to `Stratus preview removed.`
- **Stratus console/API:** `https://console.apps.49-12-105-22.sslip.io`;
  on the dev machine the admin token (if present) is
  `/tmp/stratus-host-token` (never commit it). The acceptance host
  `stratus-acceptance` (`49.12.105.22`) runs chart `0.4.0` revision 18; SSH
  is firewall-restricted to the owner's current IP.
- **Build cache gotcha:** preview/build Jobs mount
  `default/stratus-build-cache`. If it is missing the build Job stays
  `Pending` with `persistentvolumeclaim "stratus-build-cache" not found`.
  Recreate it from the chart template:
  `helm template stratus deploy/helm/stratus -n stratus-system -f /root/stratus-values.yaml --show-only templates/build-cache.yaml | kubectl apply -f -`
  (the PVC is a pre-install hook with `keep`; an existing release does not
  recreate it on upgrade).
- **Preview builds are cold when the cache is empty:** a cold Siren build can
  take ~15–20 minutes on the acceptance host; warm builds are much faster.
  Do not assume the webhook/comment is broken while the build Job is running.

## Next loop candidates

### MVP validation plan via Stratus (agreed 2026-12-23)

The remaining MVP items are validation/hardening evidence, not product
features. Siren already runs on Stratus (Laravel Rust runtime, managed
pgvector Postgres, Valkey, managed queue, Reverb, one-off commands), so Stratus
is the validation platform. Do **not** run heavy benchmarks on the shared
`stratus-acceptance` host (Hetzner CX23, 2 vCPU / 4 GB, ~13 GiB free); the
gateway also defaults to 50 rps / burst 100 per pod (`gateway.rateLimit`).

Order:

1. **Temporary dedicated Stratus host** (unblocked; small Hetzner spend —
   Hetzner pricing API 2026-12-23: cpx41 8 vCPU/16 GB/240 GB is $0.0609/hr net
   plus $0.001/hr IPv4, so an 8-hour run is roughly $0.50; under $1 typical,
   $2–3 with retries or a full day).
   - Provision a temporary `cpx41` with `~/.config/stratus/hetzner-token`;
     install published Stratus v0.4.0 (one-command k3s installer; see
     `../laravel-oc/docs/12-first-install.md` and the fresh-host acceptance
     pattern in `../laravel-oc/docs/08-current-state.md`).
   - Deploy Siren with managed Postgres (`vector` extension, 10–20 GB
     storage), Valkey, queue workers, and Reverb.
   - **100k incident search benchmark:** run `spike:seed-incidents
     --count=100000`, `search:import Incident`, and timed keyword/semantic/
     hybrid `spike:search` queries via Stratus one-off commands; record seed,
     index build, and query latency.
   - **10k fan-out benchmark:** run on the Stratus managed Valkey queue +
     workers (`spike:seed-subscribers --count=10000`, declare + update an
     incident, log mailer, concurrency 4/8); measure enqueue-to-completion and
     duplicate rate against the <60 s / zero-duplicates target.
   - **1k/5k RPS sustained load:** raise `gateway.rateLimit.rps`/`burst` and
     gateway replicas, set Siren replicas and CPU/memory sizing, run k6/vegeta
     from outside the host; record p50/p95/p99, error rate, memory, wake, and
     gateway vs direct-to-app. Compare to the local `ab` baseline and the
     Phase 0 E2 target (p95 <100 ms at 1k RPS).
   - Optional: 1k Reverb connection probe (`scripts/reverb-load.mjs`) against
     managed Reverb.
   - Record results in `docs/07-verification-log.md`, delete the temporary
     server and Stratus resources, and confirm disk headroom.
   - **Modest CX23 variant (2026-12-23):** if a dedicated larger host is not
     wanted, the MVP evidence can be scaled down to fit a CX23 (2 vCPU / 4 GB
     + 2 GiB swap, 40 GB): a temporary CX23 costs $0.0104/hr + $0.001/hr IPv4
     (~$0.09 for 8 hours), or use a throwaway app/env on `stratus-acceptance`
     for $0 (shared host; short off-peak runs, no production impact).
     - Search: **10k incidents** on managed pgvector Postgres (10k × 1536 f32
       ≈ 61 MB; local baseline 10k import 53s, keyword 94.6 ms / semantic
       23.5 ms / hybrid 156.4 ms). This is the Phase 0 E6 gate; **100k** is
       scale hardening and can stay deferred/post-MVP.
     - Fan-out: **10k subscribers** on Stratus managed Valkey queue + workers
       (log mailer, concurrency 4/8; local baseline 9.22 s at concurrency 4,
       58.33 s at concurrency 1); record actual time and zero duplicates even
       if the 2 vCPU host misses the 60 s target.
     - Public page load: **50/100/250 RPS sustained 2–5 min** (optional 500 RPS
       smoke) with `gateway.rateLimit` raised for the test; record p50/p95/p99,
       errors, memory, ETag/304, and gateway cache hits. Defer sustained
       1k/5k RPS to a dedicated host as post-MVP scale hardening.
     - Cold Siren Rust build on a CX23 takes ~17 min with swap (warm ~2 min);
       use a prebuilt image or warm cache where possible.
     - **Chosen 2026-12-23: reuse `stratus-acceptance`** with a throwaway
       environment on app `siren` (e.g. `bench`) deployed from the existing
       prebuilt image
       `stratus-registry.stratus-system.svc.cluster.local:5000/siren:manual-28`
       (commit `2343833`; no rebuild), plus throwaway managed Postgres
       (`vector` extension, 2 GB), Valkey/cache and queue. Run `db:seed` via
       `env-run`, keep runs short/off-peak (2 vCPU shared with production),
       set per-environment `--rate-limit-per-second/--rate-limit-burst` for
       the load test, and delete the bench env/resources afterwards. No Siren
       code change is required: `spike:seed-incidents`, `search:import`,
       `spike:search`, `spike:seed-subscribers`, `incidents:declare`,
       `incidents:update`, `queue:work --concurrency=4|8` and `db:seed` are all
       in that image. Optional later: a `spike:*` p50/p95 latency and
       delivery-summary command (currently `spike:search` prints one query
       duration and deliveries are read from the console/DB). The local main
       commits after `2343833` (loops 3–8) are not in the prod image; they are
       not needed for these modest tests.
2. **Real embedding provider** (unblocked code work; provider/model choice +
   API key still an owner decision): implement e.g. OpenAI
   `text-embedding-3-small` (1536 dims, matching the pgvector schema) behind
   the `Embedder` seam in `src/services/embeddings.rs`, add a deployed
   command/harness entry point, and run `tests/fixtures/search_relevance.json`
   on Stratus.
3. **Credential-gated / owner decisions:**
   - Resend provider-level duplicate suppression (verified domain + API key;
     `DeliverNotification` already sends `Idempotency-Key: delivery:<id>`).
   - SQS comparison: provide AWS/SQS credentials (Stratus has no native SQS
     adapter; external queue via env/workers only) or drop it and use the
     Stratus Valkey/database queue benchmark as fan-out evidence.
   - Post-beta backlog (custom domains/TLS, multiple status pages per team,
     Slack/PagerDuty/Datadog integrations, billing, AI drafting) — see
     `docs/project-plan.md` §3.3; do not start without an owner decision.

Fallback for the 100k benchmark without a temporary host: `/` now has ~3.5 GiB
free and `/Volumes/PortableSSD` has ~1.5 TiB free, so a local run is possible
with the pgvector data dir on the SSD, but Stratus numbers are the acceptance
evidence.

Unblocked, pick one per loop:

- Start the MVP validation plan above (step 1 or step 2).

Blocked / needs decision or external credentials:

- Real embedding provider choice + API key (step 2 code is unblocked; live
  evaluation waits on credentials).
- Resend provider-level duplicate suppression (verified domain + API key).
- SQS comparison (AWS/SQS credentials or drop in favor of Stratus queue).
- Post-beta backlog (owner decision).

## Gotchas

- **Realtime on Stratus:** browser live props read `window.__SIREN_REVERB__`
  injected from runtime `REVERB_*` (Stratus builds do not receive
  `VITE_REVERB_*` at build time). Managed Reverb connections survive app
  deploys. The Stratus gateway buffers long-lived SSE `/events` responses
  (0 bytes/8–17s); the public status page now switches to `/status-version`
  polling after a 5-second SSE open timeout, so public updates work on Stratus
  without SSE. SSE works directly/local. Preview managed Reverb is opt-in
  (`stratus-cli reverb <env> --enable --allowed-origins <preview-host>`).
- **Squash merges:** Stratus deploys from `main`; keep PR branches up to date
  and expect a new production deployment after a merge.
- **Local tests:** `cargo test` requires Postgres/pgvector; the test harness
  refreshes the configured database. Use a disposable local database.
- **Auth in tests:** tests use `src/testing.rs` with memory cache/session,
  sync queue, log mail/SMS, and discarded broadcasts; production env is in
  `.env`/Stratus environment variables.
- **Embedder vs search engine:** `EMBEDDING_PROVIDER=local` (default) uses
  the deterministic bag-of-words embedder; the `dyn Embedder` trait contract
  lives in `src/services/embeddings.rs` and is registered in `src/app.rs`.
  Swap it in tests with `app.swap_as(fake)` or register a real provider in
  `src/app.rs`; live provider credentials and relevance evaluation with a real
  model remain an owner decision. `tests/search_relevance.rs` runs the
  hand-labeled fixture in `tests/fixtures/search_relevance.json` (local
  baseline: keyword 0.55, semantic 0.85, hybrid 0.90 recall@3).
- **Sentry vs OTLP:** Sentry forwarding uses the `sentry` 0.49 crate with
  tracing layers, enabled only for a valid non-empty `SENTRY_DSN`; tests set
  `SENTRY_DSN=""`. OTLP traces remain wired behind the `opentelemetry`
  feature. See `src/services/sentry.rs` and `src/app.rs`.
- **Disk:** keep `target/` and `node_modules`; delete temp preview resources,
  throwaway databases, and any extra build target dirs when done. On this
  tight disk, `cargo test` builds ~30 large test binaries; either clean
  `~/.cargo/build/laravel-rust/debug/build/siren` test target dirs or run
  targets one at a time with `CARGO_PROFILE_TEST_DEBUG=0
  CARGO_PROFILE_TEST_STRIP=symbols` and delete each binary after it runs.
- **Browser harness:** `npm run test:status-browser` needs a seeded local
  server (`SIREN_BASE_URL`, default `http://127.0.0.1:8000`) and headless
  Chrome/Chromium (`CHROME_PATH` override). It takes ~25 seconds because the
  buffered scenario waits for the 5-second SSE open timeout plus the 15-second
  poll interval.
- **Stratus SSH:** owner IP changes can make direct SSH time out; use the
  console/API or update the firewall from the Hetzner project before host
  work.

## Key documents

- `docs/07-verification-log.md` — per-loop verification record.
- `docs/09-session-performance.md` — context budget and harness hygiene.
- `docs/19-verification-index.md` — loop-to-line index.
- `docs/mvp-checklist.md` — live MVP scope tracker.
- `docs/project-plan.md` — product thesis, scope, milestones, post-beta backlog.
- `docs/operations.md` — deploy, observability, backups, incident checklist.
- `docs/README.md` — documentation index and historical Phase 0 context.
- `docs/phase-0-checklist.md` / `docs/phase-0-report.md` — historical Phase 0
  spike evidence (snapshot; current status is this file + MVP checklist).
