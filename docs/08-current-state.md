# Current state and session handoff

> Snapshot: **2026-12-23** (loop 11). Siren app + Stratus dogfood environment.
> This file is the source of truth for resuming work after a context
> compaction or a machine restart.
>
> **Compaction handoff:** `main` is clean at the loop-11 commit; local `main`
> is ahead of `origin/main` by loops 3–11 (Sentry, contract tests, embedder
> seam/relevance harness, SSE catch-up + runtime Reverb config, status page
> polling fallback, public SSE browser harness, modest Stratus validation,
> OpenCode Go embedder + live relevance evaluation, stable Resend idempotency
> key transport).
> Siren runs **Laravel Rust 0.4.0**, with runtime `window.__SIREN_REVERB__`
> from `REVERB_*` env in the Inertia root view. Production on Stratus is
> deployment 28 (`siren:manual-28`, commit `2343833`) at
> `https://production.apps.49-12-105-22.sslip.io`; `/up` 200, `/` 200,
> `/api/version` → `{"laravel":"0.4.0"}`, managed Reverb enabled at
> `ws.apps.49-12-105-22.sslip.io`. PR #7 preview verified the polling fallback
> (`/status-version` + page polling when SSE is buffered) with CI green
> (Rust + Frontend), then was closed and its preview/branch removed; it is not
> merged, so production does not yet have `/status-version`. Local suite is
> **116** Rust tests (loop 11 ran `resend_idempotency` 1 + `delivery_idempotency`
> 1 + fmt/clippy; loop 10 ran `search_relevance` 7 + `framework_contract` 8);
> full suite not re-run due tight disk; the browser harness
> `scripts/status-sse-browser.mjs` (`npm run test:status-browser`) passed
> locally against `127.0.0.1:8019`.
> **Loop 9 (2026-12-23):** modest MVP validation ran on `stratus-acceptance`
> with a throwaway `bench` env (prebuilt prod image, no code changes): 10k
> incidents on managed pgvector Postgres (seed 0.49 s, import 28.5 s, keyword
> avg 138.9 ms / semantic 17.5 ms / hybrid 245.3 ms); 10k fan-out on managed
> Valkey queue at concurrency 4 (10,003 sent, 0 failed/duplicates, 16.64 s
> publish-to-last-sent); gateway HTTPS public page 50/100/250 RPS × 60 s all
> 200 with 0 errors after temporarily raising gateway global limit 50/100 →
> 300/600 and restoring it; ETag/304 verified. All temp env/resources/cert
> secret removed; production healthy; host `/` 9.9 GiB free (was 10 GiB).
> Local disk `/` ~3.5 GiB free. See `docs/07` Loop 9 for details.
> Stratus replied (Stratus loop 897, main `7cfe689e` + `acc42544`): rate-limit
> global ceiling is intended (per-env only tightens), prebuilt-image deploys
> now warn when no deploy command is set, env-delete cert cleanup is fixed,
> and SQS-backed workers are documented; acceptance host is still v0.4.0 until
> the next Stratus release/upgrade.
> **Loop 10 (2026-12-23):** added the `opencode-go` embedder
> (`text-embedding-3-small`, 1536 dims, `OPENCODE_API_KEY`; local default
> unchanged), shared relevance service, and `spike:search-relevance` command
> (embedded fixture; cleans up seeded incidents). Live run with the OpenCode
> Go service key (stored outside repo at `~/.config/siren/opencode-go-key`,
> 7-day expiry 2026-12-30, never commit): keyword recall@3/MRR 0.55/0.55,
> semantic 1.00/1.00, hybrid 1.00/1.00; ~0.6 s/query live embedding latency;
> billing source `go`. New provider/command is local main only, not yet on
> Stratus production. Local disk `/` ~2.9 GiB free after cleanup (tight).
> **Loop 11 (2026-12-23):** Siren now overrides the `resend` mail driver with
> `src/services/resend.rs`, using the message's `Idempotency-Key` header
> (`delivery:<id>`) as the HTTP idempotency key on `POST /emails` and filtering
> it from email headers; falls back to `email.id()`, rejects attachments.
> Mocked retry test proves 500 → retry sends the same key and delivery stays
> Pending until success. **Live verified** with temporary Resend domain
> `laniapps.com` (sender `no-reply@laniapps.com`, only recipient
> `flakolefluk@gmail.com`): ran the same delivery twice (reset to Pending
> between; same idempotency key); Resend API listed exactly **1 delivered
> email**, so the retry was suppressed. Temporary test removed; local rows
> rolled back; key files remain at `~/.config/siren/` (temporary).
> **Next candidate:** none unblocked — MVP validation is complete; the SQS/Cloud
> queue comparison is deferred post-MVP by owner decision (2026-12-23), along
> with optional scale hardening (100k search, sustained 1k/5k RPS on a
> dedicated host) and the post-beta backlog. No in-flight work.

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

**Status: modest validation completed in loop 9** on `stratus-acceptance`
(throwaway `bench` env, prebuilt `siren:manual-28`, managed pgvector DB,
Valkey cache, managed queue concurrency 4, 50/100/250 RPS through the gateway;
results in `docs/07` Loop 9) **and the real OpenCode Go embedder + live
relevance evaluation completed in loop 10** (`docs/07` Loop 10). Remaining
items here are optional scale hardening or need owner decisions/credentials.

The remaining MVP items are validation/hardening evidence, not product
features. Siren already runs on Stratus (Laravel Rust runtime, managed
pgvector Postgres, Valkey, managed queue, Reverb, one-off commands), so Stratus
is the validation platform. Do **not** run heavy benchmarks on the shared
`stratus-acceptance` host (Hetzner CX23, 2 vCPU / 4 GB, ~13 GiB free); the
gateway global ceiling defaults to 50 rps / burst 100 per pod
(`gateway.rateLimit`), and per-environment limits only tighten it.

Order:

1. **Temporary dedicated Stratus host** (deferred post-MVP scale hardening;
   small Hetzner spend — Hetzner pricing API 2026-12-23: cpx41 8 vCPU/16 GB/
   240 GB is $0.0609/hr net plus $0.001/hr IPv4, so an 8-hour run is roughly
   $0.50; under $1 typical, $2–3 with retries or a full day).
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
       smoke) with the gateway global ceiling (`gateway.rateLimit` / Helm) raised
       for the test; a per-env rate limit alone cannot exceed it. Record
       p50/p95/p99, errors, memory, ETag/304, and gateway cache hits. Defer
       sustained 1k/5k RPS to a dedicated host as post-MVP scale hardening.
     - Cold Siren Rust build on a CX23 takes ~17 min with swap (warm ~2 min);
       use a prebuilt image or warm cache where possible.
     - **Done 2026-12-23 (loop 9): reused `stratus-acceptance`** with a
       throwaway `bench` environment on app `siren` from the existing prebuilt
       image
       `stratus-registry.stratus-system.svc.cluster.local:5000/siren:manual-28`
       (commit `2343833`; no rebuild), throwaway managed Postgres (`vector`
       extension, 2 GB), Valkey/cache, and queue (concurrency 4). Ran
       `migrate --force` and `db:seed --force` via `env-run`, 10k search, 10k
       fan-out, and 50/100/250 RPS public-page runs; deleted env/resources and
       a leftover cert secret afterwards. No Siren code change was needed.
       Results and the gateway global-rate-limit gotcha are in `docs/07`
       Loop 9 and below. Optional later: a `spike:*` p50/p95 latency and
       delivery-summary command (currently `spike:search` prints one query
       duration and deliveries are read from the console/DB).
2. **Done (loop 10): real embedding provider — OpenCode Go
   `text-embedding-3-small`** via OpenAI-compatible embeddings at
   `https://opencode.ai/inference/go/openai/v1/embeddings` (1536 dims,
   `$0.02/M` input tokens). Config: `EMBEDDING_PROVIDER=opencode-go`,
   `OPENCODE_API_KEY`, optional `EMBEDDING_BASE_URL`/`EMBEDDING_MODEL`;
   local remains default. Implementation in `src/services/embeddings.rs`
   batches 64 inputs, retries 3× with 200 ms exponential backoff, validates
   count/index/1536 dimensions. Shared fixture logic lives in
   `src/services/relevance.rs` (fixture embedded with `include_str!`);
   `spike:search-relevance [--team siren] [--keep]` seeds the 12 fixture
   incidents, prints per-mode recall@3/MRR/elapsed_ms, and removes them.
   Live local run against seeded Postgres: keyword **0.550/0.550**, semantic
   **1.000/1.000**, hybrid **1.000/1.000** recall@3/MRR (local baseline
   semantic 0.85/hybrid 0.90); seed 7.4 s, semantic 12.2 s, hybrid 12.9 s
   for 20 queries (~0.6 s/query external embedding latency). Official Go
   docs (`#embedding-models`/`#usage-limits`): embeddings use the Go key at
   list price, monthly limit equals plan price ($10 Go/$40 Go Plus/$15 Go
   Teams) within the subscription; usage reported `billing_source: go`.
   Re-run on a Stratus bench env after the next deploy for Stratus-hosted
   numbers.
3. **Credential-gated / owner decisions:**
   - **Done (loop 11): Resend provider-level duplicate suppression.**
     `src/services/resend.rs` overrides the built-in `resend` driver, sends
     the message's `Idempotency-Key` header (`delivery:<id>`) as the HTTP
     `Idempotency-Key` on `POST /emails`, filters it from email headers, falls
     back to `email.id()`, and rejects attachments. Mocked retry test passes;
     live verified with temporary `laniapps.com` sender
     `no-reply@laniapps.com` to `flakolefluk@gmail.com`: two attempts with the
     same delivery key produced exactly **1 delivered Resend email**
     (`id 01a2a530-32ed-7a0c-af37-e55cfef9ca3f`). No other recipients; Stratus
     production untouched. Key remains at
     `~/.config/siren/resend-api-key` (temporary; remove/revoke when done).
   - **Deferred post-MVP (owner decision 2026-12-23): SQS/Cloud queue
     comparison.** Not needed for MVP; production uses Stratus-managed Valkey
     queue (`QUEUE_CONNECTION=redis` + `siren-queue` worker) and loop 9 already
     validated 10k fan-out there (10,003 sent, 0 failed/duplicates, 16.64 s)
     plus local Redis/DB baselines. If revisited post-beta (AWS/Laravel Cloud or
     BYO SQS), Stratus v0.4 queue workers support `backend = sqs` via
     `queue-create --backend sqs --queue-url ... --region ... --access-key-id
     ... --secret-access-key ...`; it attaches to an external SQS queue
     (credentials in `<queue>-sqs`; operator injects `SQS_QUEUE_URL`,
     `SQS_REGION`, `QUEUE_BACKEND=sqs`, AWS keys) and does not provision SQS.
     Stratus main (commits `7cfe689e`, `acc42544`) documented this.
   - Post-beta backlog (custom domains/TLS, multiple status pages per team,
     Slack/PagerDuty/Datadog integrations, billing, AI drafting) — see
     `docs/project-plan.md` §3.3; do not start without an owner decision.

Fallback for the 100k benchmark without a temporary host: `/Volumes/PortableSSD`
has ~1.5 TiB free (local `/` is usually tight, ~0.9–3.5 GiB), so a local run
is possible with the pgvector data dir on the SSD, but Stratus numbers are the
acceptance evidence.

Unblocked, pick one per loop:

- None currently unblocked. MVP validation is complete: modest Stratus
  validation (loop 9), live OpenCode Go relevance evaluation (loop 10), and
  live-verified Resend duplicate suppression (loop 11).

Blocked / needs decision or external credentials:

- None for MVP.

Deferred post-MVP (owner decisions 2026-12-23):

- SQS/Cloud queue comparison — not needed for MVP; keep Stratus Valkey queue
  evidence (loop 9). Revisit only if AWS/Laravel Cloud/BYO SQS becomes a target.
- Optional scale hardening: 100k incident search and sustained 1k/5k RPS on a
  temporary dedicated host.
- Post-beta backlog (custom domains/TLS, multi-page, integrations, billing,
  AI drafting, etc.).

## Gotchas

- **Realtime on Stratus:** browser live props read `window.__SIREN_REVERB__`
  injected from runtime `REVERB_*` (Stratus builds do not receive
  `VITE_REVERB_*` at build time). Managed Reverb connections survive app
  deploys. The Stratus gateway buffers long-lived SSE `/events` responses
  (0 bytes/8–17s); the public status page now switches to `/status-version`
  polling after a 5-second SSE open timeout, so public updates work on Stratus
  without SSE. SSE works directly/local. Preview managed Reverb is opt-in
  (`stratus-cli reverb <env> --enable --allowed-origins <preview-host>`).
- **Stratus gateway rate limiting (confirmed intended):** the gateway global
  per-host/client-IP bucket (`GATEWAY_RATE_LIMIT_RPS` /
  `GATEWAY_RATE_LIMIT_BURST`, chart `gateway.rateLimit`, default 50 rps /
  burst 100 per pod) is a deliberate **hard ceiling**; per-environment
  `rateLimitPerSecond`/`rateLimitBurst` only tightens it
  (`effective = min(global, env)`), so raising the env limit above global has
  no effect. Stratus documented this in OpenAPI, CLI/MCP help, dashboard
  hints, chart/README/docs/12/17/30 and gateway comments on main (`7cfe689e` /
  `acc42544`; Stratus loop 897). For a higher ceiling, raise `gateway.rateLimit`
  via Helm (loop 9 temporarily raised the gateway deployment env to 300/600
  for 100/250 RPS, then restored 50/100 and rolled out). The acceptance host
  is still chart `0.4.0` revision 18 until the next Stratus release/upgrade.
  The public page also carries `Set-Cookie` (XSRF/session) in responses, so
  don't assume gateway response caching; ETag/304 works.
- **Throwaway Stratus env cleanup:** prebuilt-image environments intentionally
  do not inherit the runtime deploy default (`env-create --image` without
  `--deploy-command` leaves `deployCommand` empty), so a prebuilt deploy does
  not run migrations; set `--deploy-command '/usr/local/bin/siren migrate
  --force'` or run `./siren migrate --force` and `db:seed --force` via
  `env-run`. Stratus main (`acc42544`) now returns deploy warnings for this
  and prints them in the CLI; the acceptance host on `0.4.0` does not yet.
  `env-delete` leaving the cert-manager `Certificate`/TLS secret is fixed on
  Stratus main (`7cfe689e`); until the acceptance host upgrades, delete
  `stratus-cert-<host>...` Certificate then Secret in `stratus-system` after
  `env-delete`, then delete queue/database/cache resources.
- **Squash merges:** Stratus deploys from `main`; keep PR branches up to date
  and expect a new production deployment after a merge.
- **Local tests:** `cargo test` requires Postgres/pgvector; the test harness
  refreshes the configured database. Use a disposable local database.
- **Auth in tests:** tests use `src/testing.rs` with memory cache/session,
  sync queue, log mail/SMS, and discarded broadcasts; production env is in
  `.env`/Stratus environment variables.
- **Embedder vs search engine:** `EMBEDDING_PROVIDER=local` (default) uses
  the deterministic bag-of-words embedder; `EMBEDDING_PROVIDER=opencode-go`
  plus `OPENCODE_API_KEY` uses OpenCode Go `text-embedding-3-small` (1536
  dims; `EMBEDDING_BASE_URL`/`EMBEDDING_MODEL` overridable). The `dyn Embedder`
  trait contract lives in `src/services/embeddings.rs` and is registered in
  `src/app.rs`; tests swap with `app.swap_as(fake)` or fake HTTP. The fixture
  in `tests/fixtures/search_relevance.json` (12 incidents/20 queries) runs in
  `tests/search_relevance.rs` (local baseline: keyword 0.55, semantic 0.85,
  hybrid 0.90 recall@3) and via `spike:search-relevance [--team siren]
  [--keep]` against a seeded app (live OpenCode Go: 0.55/1.00/1.00; ~0.6 s
  per live query embedding). Key file lives outside repo at
  `~/.config/siren/opencode-go-key` (7-day expiry 2026-12-30). For Stratus,
  set `OPENCODE_API_KEY` as a bench-env secret and re-run after deploying
  this code.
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
