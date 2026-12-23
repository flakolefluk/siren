# Verification log

> Per-loop verification record for Siren. Loop numbers also appear in
> `docs/08-current-state.md` and `docs/19-verification-index.md`. Keep each
> entry short: what shipped, how it was verified, and any follow-up.

## Loop 11 — Stable Resend idempotency key across delivery retries (2026-12-23)

- Added `src/services/resend.rs` implementing `laravel::mail::Transport` and
  overrode the built-in `resend` driver in `src/app.rs` via
  `app.mail().extend("resend", ...)` using the `MailerConfig::Resend` settings
  (key, endpoint, timeout). It sends `POST {endpoint}/emails` with the message's
  `Idempotency-Key` header (`delivery:<id>`, already set by
  `DeliverNotification`) as the **HTTP** `Idempotency-Key`, filters that header
  out of the email-header payload, and falls back to `email.id()` when absent.
  Supports from/to/cc/bcc/reply_to/subject/html/text/custom headers/tags;
  rejects missing API key and unsupported attachments; non-2xx goes through
  `ensure_successful` so queued retry classification is unchanged.
- Tests: new `tests/resend_idempotency.rs` — **1 passed**: app configured with
  `MAIL_MAILER=resend` + `RESEND_API_KEY=re_test_key`; fake Resend returns 500
  then 200; `DeliverNotification` attempt 1 fails and leaves the delivery
  `Pending`; attempt 2 succeeds; both recorded HTTP requests to
  `https://api.resend.com/emails` carry the same
  `idempotency-key: delivery:<id>` header, the internal header is absent from
  the JSON `headers`, and the delivery becomes `Sent`. Existing
  `tests/delivery_idempotency.rs` — 1 passed. `cargo fmt --check`;
  `cargo clippy --all-targets -- -D warnings`.
- **Live provider verification (2026-12-23, temporary Resend domain
  `laniapps.com`, sender `no-reply@laniapps.com`, recipient only
  `flakolefluk@gmail.com`):** Resend API confirmed `laniapps.com` verified
  (`sending: enabled`, `us-east-1`). A temporary integration test (not
  committed; removed afterward) configured `MAIL_MAILER=resend`,
  `RESEND_API_KEY` from `~/.config/siren/resend-api-key`,
  `MAIL_FROM_ADDRESS=no-reply@laniapps.com`, `MAIL_FROM_NAME=Siren`; it seeded
  one subscriber (`flakolefluk@gmail.com`), one subscription, one update and
  one pending delivery, ran `DeliverNotification` (succeeded, status Sent),
  reset the delivery to Pending, and ran the same delivery job again (same
  `delivery:<id>` idempotency key; succeeded, status Sent). `GET
  https://api.resend.com/emails` afterward returned **exactly 1 email**
  (`id 01a2a530-32ed-7a0c-af37-e55cfef9ca3f`, to
  `flakolefluk@gmail.com`, from `Siren <no-reply@laniapps.com>`, subject
  `Siren Resend live verification: Identified`, `last_event: delivered`), so
  Resend suppressed the retry and Siren's stable HTTP key works live. Local DB
  rows rolled back; temporary test deleted; no other recipients; Stratus
  production untouched. Key file remains at
  `~/.config/siren/resend-api-key` for now (temporary).
- Follow-up: live Resend verification complete. SQS/Cloud queue comparison is
  deferred post-MVP by owner decision (2026-12-23) — production uses the
  Stratus-managed Valkey queue validated in loop 9. Remaining optional work is
  scale hardening and post-beta backlog. Full suite not re-run due tight local
  disk.

## Loop 10 — OpenCode Go embeddings + live relevance evaluation (2026-12-23)

- Added the `opencode-go` embedder in `src/services/embeddings.rs`:
  OpenAI-compatible `POST {EMBEDDING_BASE_URL}/embeddings` (default
  `https://opencode.ai/inference/go/openai/v1`), model `text-embedding-3-small`
  (1536 dims), `encoding_format=float`, bearer `OPENCODE_API_KEY`, 64-input
  batches, 3 attempts with exponential 200 ms backoff, and response
  count/index/dimension validation. Config in `src/config/services.rs`:
  `EMBEDDING_PROVIDER` (`local` default or `opencode-go`), `EMBEDDING_BASE_URL`,
  `EMBEDDING_MODEL`, `OPENCODE_API_KEY`; `.env.example` updated.
- Extracted fixture/evaluation into `src/services/relevance.rs` with the
  fixture embedded at compile time (`include_str!`), so the runtime image can
  run it. Added `spike:search-relevance [--team siren] [--keep]`: seeds the 12
  fixture incidents, prints per-mode recall@3/MRR/elapsed_ms, then removes the
  seeded incidents unless `--keep`.
- Verification: `tests/search_relevance.rs` **7 passed** (unknown provider,
  missing key, mocked request/auth/model/dimensions, 65-input batching → 2
  requests, wrong-dimension rejection, local fixture baseline, fake embedder
  swap); `framework_contract` **8 passed**; `cargo fmt --check`;
  `cargo clippy --all-targets -- -D warnings`; `spike:search-relevance --help`.
  Full suite was not re-run because local disk was ~0.9 GiB free.
- Live evaluation with the OpenCode Go service key (`models:read` +
  `models:request`, expiry 2026-12-30; key kept outside the repo) against local
  Postgres `siren` (seeded):
  - `fixture incidents=12 queries=20 provider=opencode-go model=text-embedding-3-small seed_ms=7382`
  - `keyword recall@3=0.550 mrr=0.550 elapsed_ms=21`
  - `semantic recall@3=1.000 mrr=1.000 elapsed_ms=12235`
  - `hybrid recall@3=1.000 mrr=1.000 elapsed_ms=12906`
  - Fixture cleanup verified: 0 fixture incidents remained. ~0.6 s/query live
    embedding latency from local dev (external API); seed includes 12 incident
    embeddings. Usage response reported `billing_source: go`.
- Follow-up: this provider/command is on local main only (not deployed to
  Stratus production); re-run on a throwaway Stratus bench env after the next
  deploy if we want Stratus-hosted relevance numbers too.

## Loop 9 — Modest MVP validation on Stratus acceptance (2026-12-23)

- No Siren code changes; deployed the existing production image
  (`stratus-registry.stratus-system.svc.cluster.local:5000/siren:manual-28`,
  commit `2343833`) to a throwaway `bench` environment on app `siren` at
  `bench.apps.49-12-105-22.sslip.io`, backed by throwaway `siren-bench-db`
  (Postgres 17, `vector` extension, 2 GB), `siren-bench-cache` (Valkey, 256 MB,
  noeviction), and `siren-bench-queue` (managed Valkey queue, one worker,
  concurrency 4). `env-create --image` did not set `deployCommand`, so
  migrations ran via `env-run` (`/usr/local/bin/siren migrate --force`);
  `db:seed --force` seeded team `siren`.
- **10k search on Stratus-managed pgvector Postgres:** `spike:seed-incidents
  siren --count=10000` took **0.49 s**; `search:import Incident` embedded
  10,000 rows in **28.5 s**. Five queries per mode: keyword **123–182 ms**
  (avg 138.9 ms), semantic **11–26 ms** (avg 17.5 ms), hybrid **199–319 ms**
  (avg 245.3 ms). One keyword query (`database connection timeouts`) returned
  0 while semantic/hybrid returned 10; no errors. Local baseline was 94.6 /
  23.5 / 156.4 ms and import 53.47 s.
- **10k fan-out on Stratus-managed queue:** `spike:seed-subscribers` seeded
  10,000 load-test subscribers (10,003 subscriptions) in 0.65 s. Declared
  incident #10001 and ran `incidents:update 10001 identified ...` via managed
  worker concurrency 4: **10,003 deliveries, 10,003 sent, 0 failed, 10,003
  distinct subscriptions and idempotency keys, 0 duplicate groups**. DB time
  from `published_at` to last `sent_at` was **16.64 s** (send window 14.68 s),
  under the 60 s target; `failed_jobs=0`, `jobs=0`. Local baseline was 9.22 s
  at concurrency 4.
- **Public page load through the Stratus gateway (HTTPS):** ETag/304 verified
  (`etag: "2026-12-23T14:14:51.312637Z"`, `If-None-Match` → 304; `cache-control:
  public, max-age=10, s-maxage=10, stale-while-revalidate=60`). At 50 rps × 60 s
  (default gateway limit): 3,000/3,000 200, 0 errors, 49.8 rps actual, p50
  240.83 ms / p95 316.16 ms / p99 678.44 ms from the laptop over WAN. A 100 rps
  run with only the per-environment limit raised to 300/600 still hit the
  gateway global default: 3,065 200 / 2,935 429. Temporarily setting the
  gateway deployment env `GATEWAY_RATE_LIMIT_RPS=300`/`BURST=600` (rolled out,
  then restored to 50/100) gave **100 rps × 60 s: 6,000/6,000 200** (p50
  230.20 / p95 233.23 / p99 665.55 ms) and **250 rps × 60 s: 15,000/15,000
  200** (p50 223.48 / p95 228.54 / p99 661.78 ms), 0 errors both. WAN round
  trip is ~230 ms (connect 244 ms, TLS 467 ms, TTFB 703 ms for one curl), so
  p50 ≈ one RTT; server/edge overhead is not isolated by the remote generator
  and p95 <100 ms is not provable from the laptop.
- Production `siren` stayed healthy: `/up` 200 and `/` 200 after every load
  run; control plane `status` ok. Cleanup deleted the bench env, queue, DB,
  cache, and a leftover cert-manager cert secret; gateway env restored to
  `50/100` and rolled out; routes/DB/cache/queue only production remain; pod
  count 31 and job count 8 match pre-test; host `/` 9.9 GiB free (was 10 GiB).
- Stratus response (Stratus loop 897, commits `7cfe689e` + `acc42544` on
  main; Siren repo untouched): (1) rate-limit precedence is **intended** — the
  global per-host/client-IP limit is a hard ceiling and per-env limits only
  tighten it (`min(global, env)`); documented in OpenAPI/CLI/MCP/dashboard/
  docs/gateway comments; raise `gateway.rateLimit` via Helm for a higher
  ceiling. (2) Prebuilt images intentionally don't inherit runtime deploy
  defaults; Stratus now warns at deploy time/CLI when no `--deploy-command` is
  set. (3) `env-delete` cert-manager Certificate/TLS secret leak is fixed
  (`EnvironmentTarget::delete` now removes certs, including preview/app
  cascade); live-verified on kind. (4) External SQS-backed queue workers are
  documented across README/docs/OpenAPI/CLI help (no SQS provisioning).
  Verification on Stratus: control-plane 426 tests, fmt, dashboard
  types/build, OpenAPI, docs-check, live API warning + cert cleanup.
- Follow-up: 100k search and sustained 1k/5k RPS remain post-MVP scale
  hardening; SQS/Resend/live-embedding checks still need credentials or an
  owner decision. Optional Siren `spike:*` report commands could summarize
  p50/p95 and delivery counts.

## Loop 8 — Public status page browser harness (2026-12-22)

- Added `scripts/status-sse-browser.mjs` (`npm run test:status-browser`): a
  zero-dependency Node + Chrome DevTools harness that proxies the real status
  page from `SIREN_BASE_URL` (default `http://127.0.0.1:8000`,
  `SIREN_STATUS_PATH` for explicit teams) and controls `/events` and
  `/status-version` in headless Chrome/Chromium (`CHROME_PATH` override). It
  checks that a fast SSE stream stays on SSE past the 5-second open timeout and
  reloads on a new version; that a buffered SSE response (headers/body held
  open like the Stratus gateway) closes `EventSource` and polls
  `/status-version` after 5 seconds, does not reload on an unchanged first
  poll, and reloads on a changed second poll; and that a server-dropped SSE
  stream reconnects through `EventSource`, catches up to the new version, and
  reloads without polling.
- Fixed a reload race the harness exposed: the status page now sets a
  `reloading` guard (and marks `pagehide`) before calling `location.reload()`,
  so the old document's `EventSource` error/timeout path cannot start a spurious
  `/status-version` poll during navigation. Extended `tests/status_page.rs` to
  pin `reloadPage`, `polling || reloading`, and `pagehide` in the rendered page.
- Verification: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `npm run types:check`, `npm run check`, and `npm run build` passed. Full
  `cargo test` passed **111** tests across 31 targets (`status_page` 8/8), run
  one target at a time with linked test binaries removed afterwards to respect
  the tight disk (~0.67 GiB free after checks).
- Live local server (`127.0.0.1:8019`, seeded Postgres): `/up` 200 and `/` 200
  with version `2026-12-23T00:19:29.248448Z`; `SIREN_BASE_URL=http://127.0.0.1:8019
  node scripts/status-sse-browser.mjs` passed all scenarios: fast SSE reload
  after update in 32ms, buffered polling fallback in 20058ms, SSE reconnect in
  3559ms. Stopped the server and removed temp logs/profile dirs.
- Follow-up: no unblocked candidates remain; the 100k incident search benchmark
  is still blocked on local disk.

## Loop 7 — Status page polling fallback for buffered SSE gateways (2026-12-22)

- Added lightweight JSON status-version endpoints at `/status-version` and
  `/{team}/status-version` returning `{ "version": "<snapshot version>" }` with
  `cache-control: no-store`, reusing the cached status snapshot so polling
  stays cheap and matches the page's embedded `data-status-version`.
- The public status page now embeds `data-status-version-url`; its client
  script closes `EventSource` and starts polling `/status-version` every 15
  seconds when SSE has not opened within 5 seconds or is permanently closed,
  and also falls back when `EventSource` is unavailable. Direct SSE reconnect
  behavior is unchanged.
- Tests: added endpoint/version-change/404 coverage in `tests/status_page.rs`
  and route-list contract entries in `tests/framework_contract.rs`; full suite
  **111** tests across 31 targets.
- Verification: `cargo fmt --check`, `cargo clippy --offline --all-targets --
  -D warnings`, `npm run types:check`, and `npm run check` passed. Tests ran
  one target at a time with `CARGO_PROFILE_TEST_DEBUG=0
  CARGO_PROFILE_TEST_STRIP=symbols` and linked test binaries removed after
  each target to respect tight disk (~0.9 GiB free).
- Local live server (`127.0.0.1:8018`): `/up` 200, `/` 200 with matching
  `data-status-version` and `data-status-version-url="/status-version"`,
  `/status-version` 200 JSON with `cache-control: no-store`, `/events?once=1`
  200.
- Stratus preview (PR #7, `https://pr-7.apps.49-12-105-22.sslip.io`, commit
  `6509ab3`): `/up` 200, `/` 200 with poll JS and
  `data-status-version-url="/status-version"`, `/status-version` 200 JSON
  matching the page version with `cache-control: no-store`, `/events?once=1`
  200 in 0.71s, long-lived `GET /events` still buffered by the gateway (**0
  bytes over 8 s**), `/api/version` → `{"laravel":"0.4.0"}`, and CI (Rust +
  Frontend) passed. Reverb code/config was unchanged from loop 6 (which
  verified managed Reverb connect/subscribe); production still serves the old
  deployment and returns 404 for `/status-version`. Closed PR #7 and deleted
  the branch; Stratus removed the preview (`/up` 404). Follow-up: public SSE
  catch-up browser harness is the next unblocked candidate.

## Loop 6 — SSE reconnect catch-up + runtime Reverb config (2026-12-22)

- Public status pages now embed `data-status-version`; the `/events` SSE stream
  sends the current version as soon as a client connects, and the client
  reloads only when that version differs. A browser that reconnects after a
  deploy or disconnect catches up on updates it missed instead of waiting for
  the next incident change.
- Added `ReverbClient` config (`REVERB_APP_KEY/HOST/PORT/SCHEME`) shared to the
  Inertia root view as `window.__SIREN_REVERB__`; `resources/js/app.tsx` spreads
  it into `configureEcho`. Stratus builds do not receive `VITE_REVERB_*` at
  build time (the production bundle had `key: void 0`), so the browser now gets
  the runtime host/key from the server.
- Tests: extended `tests/status_page.rs` (embedded version, initial SSE event
  matches it, version changes after an update) and added a runtime Reverb root
  view contract to `tests/framework_contract.rs`; full suite **110** tests.
- Verification: `cargo fmt --check`, `cargo clippy --offline --all-targets --
  -D warnings`, `npm run types:check`, `npm run check`, and `npm run build`
  passed. Full `cargo test` passed **110** tests across 31 targets (one target
  at a time with `CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_STRIP=symbols`;
  linked binaries removed after each target).
- Live Stratus preview (PR #6, `https://pr-6.apps.49-12-105-22.sslip.io`,
  commit `0608a7d`): `/up` 200, `/` 200 with
  `data-status-version="2026-12-21T13:36:30.810439Z"`, `/api/version` →
  `{"laravel":"0.4.0"}`, `/events?once=1` 200 with the matching version. After
  logging in, `/app` root view carried `window.__SIREN_REVERB__` with
  `wsHost=ws.siren-pr-6.apps...`, port 443, TLS, and a 32-char runtime key.
  Enabled managed Reverb on the preview; a WebSocket client opened in **696 ms**,
  `connection_established` in **703 ms**, and `status-page.1` subscribed in
  **942 ms**.
- Live comparison: the Stratus gateway buffers long-lived SSE responses:
  `GET /events` returned **0 bytes over 17 s** (no headers or initial event),
  while `/events?once=1` returned 200 only when the stream closed. Managed
  Reverb delivers over the same host normally. Locally (direct server, queue
  worker running), an incident update reached Reverb in **~0.75 s** after
  command start versus **~4.0 s** for SSE's 5-second poll; direct SSE initial
  event and reconnect work. Treat Reverb as primary on Stratus and SSE as the
  local/self-hosted fallback until the gateway streams SSE.
- Reconnect-after-deploy: an Echo/pusher WebSocket client to the preview's
  managed Reverb stayed open and subscribed across deployment 33 (commit
  `0608a7d`, image `manual-33`; pongs at 60s intervals throughout the build and
  rollout, no close). Managed Reverb is independent of the app Deployment, so
  app deploys do not drop sockets; when a connection does drop, the probe
  reconnected in **1.897 s** (Inertia 3.11 also refreshes live props on
  transport reconnect). Preview and its Reverb resource are removed after
  verification.

## Loop 5 — Pluggable embedder seam + relevance harness (2026-12-22)

- Added `async-trait` and a swappable `Embedder` trait in
  `src/services/embeddings.rs` with `LocalEmbedder` as the default. The new
  `Embeddings` config section reads `EMBEDDING_PROVIDER` (default `local`);
  `src/app.rs` registers the provider as `dyn Embedder`, resolves it through
  the search embedder callback, and builds it at boot so unknown providers
  fail with a clear error. Tests pin `EMBEDDING_PROVIDER=local`; `.env.example`
  documents the default.
- Added `tests/fixtures/search_relevance.json` with 12 hand-labeled incidents
  and 20 queries, and `tests/search_relevance.rs` (**3** tests): the relevance
  harness measures recall@3 and MRR for keyword, semantic, and hybrid search
  against the local baseline (keyword 0.550/0.550, semantic 0.850/0.850,
  hybrid 0.900/0.900); a custom fake `Embedder` is swapped in with
  `swap_as` to prove semantic search uses the provider seam and records the
  embedded texts; an unknown provider name is rejected.
- Verification: `cargo fmt --check`, `cargo clippy --offline --all-targets --
  -D warnings`, `npm run types:check`, and `npm run check` passed. Full `cargo
  test` passed **108** tests across 31 targets (105 existing + 3 new), run one
  target at a time with linked test binaries removed afterward to respect the
  tight disk (~0.6–1.7 GiB free). No user-visible behavior changed, so no live
  server verification was needed.
- Follow-up: live provider choice/credentials and hand-labeled relevance
  evaluation with a real model remain an owner decision; next candidate is the
  reconnect-after-deploy + SSE comparison (needs a live Stratus preview).

## Loop 4 — Framework contract tests (2026-12-22)

- Added `tests/framework_contract.rs` with **7** upgrade-contract tests:
  `route:list --json` assertions for the web/API/channel/workflow/fallback
  routes plus `/up` and `/api/version` health checks; model factories,
  filters, `update!`, deletes, and `Membership::role_for`; direct
  `IncidentPolicy`/`ServicePolicy`/`TeamPolicy` allow/deny decisions for
  owners, viewers, and outsiders; `IncidentLifecycle` start, step, sleep,
  wait, resume, and retry counts; `queue::fake()` dispatch of
  `DeliverNotification` onto the `notifications` queue; Inertia shared props,
  component props, and partial reloads; and web/JSON validation error
  contracts.
- Verification: `cargo fmt --check`, `cargo clippy --offline --all-targets --
  -D warnings`, `npm run types:check`, and `npm run check` passed. Full `cargo
  test` passed **105** tests (98 existing + 7 new). Because local disk was
  tight (~1.5 GiB free), test targets were run one at a time with
  `CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_STRIP=symbols` and linked
  binaries removed after each target. No user-visible behavior changed, so no
  live server verification was needed.
- Follow-up: next candidate is the reconnect-after-deploy + SSE comparison
  (needs a live Stratus preview).

## Loop 3 — Sentry error forwarding (2026-12-22)

- Added `sentry = 0.49` (with `tracing`) and `tracing-subscriber`; new
  `src/services/sentry.rs` parses `SENTRY_DSN` from the `Sentry` config
  section, initializes Sentry only for a valid non-empty DSN, and logs a
  warning instead of panicking on an invalid one. Added
  `SENTRY_TRACES_SAMPLE_RATE` (default `0.0`, validated to `0.0..=1.0`).
- `src/app.rs` registers Sentry's `SpanLayer` (`DEBUG`), `LogLayer` (`INFO`),
  and `ErrorLayer` (`ERROR`, so framework 5xx errors become Sentry issues)
  only when a valid DSN is configured, and resolves the `SentryGuard` in the
  `booted` hook so the guard lives in the container and flushes on shutdown.
  `src/testing.rs` forces `SENTRY_DSN=""` so tests stay offline.
- Updated `.env.example`, `docs/operations.md`, `docs/mvp-checklist.md`,
  `README.md`, and `docs/README.md`; marked Sentry forwarding complete.
- Verification: `cargo fmt --check`, `cargo clippy --offline --all-targets --
  -D warnings`, `npm run types:check`, and `npm run check` passed. Full `cargo
  test` passed **98** tests (including 2 new tests in `tests/sentry.rs` for
  missing and invalid DSNs being no-ops with no Sentry client). Because the
  local disk is tight, test targets were run one at a time with
  `CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_STRIP=symbols` and linked
  binaries removed after each target.
- Live verification: local binary migrated and seeded a fresh local Postgres,
  ran on `127.0.0.1:8017` with empty `SENTRY_DSN` (`/up` 200, `/` 200), and
  `SENTRY_DSN=not-a-dsn ./siren route:list` exited 0 with the invalid-DSN
  warning. Stopped the server and removed temp files afterwards.

## Loop 2 — Loop harness and docs refresh (2026-12-22)

- Added the Siren loop contract: `AGENTS.md` **Working in loops**, context
  budget and disk discipline; `docs/07-verification-log.md`,
  `docs/08-current-state.md`, `docs/09-session-performance.md`, and
  `docs/19-verification-index.md`; `scripts/ralph.sh` adapted from the Stratus
  fresh-session loop runner.
- Refreshed stale high-level docs: `README.md` and `docs/README.md` now
  describe the root status page, Laravel Rust 0.4, the current test count, and
  the loop workflow; historical Phase 0 docs are marked as snapshots.
- Verification: `bash -n scripts/ralph.sh`, `scripts/ralph.sh --help`,
  `cargo fmt --check`, `npm run types:check`, `git diff --check`.

## Loop 1 — Laravel Rust 0.4 + root status page on Stratus (2026-12-22)

- Rebased the local `Upgrade to Laravel Rust 0.4` commit onto `origin/main`
  (root status page PR #1) and opened Siren PR #5 (`feat/laravel-rust-0.4`).
- Stratus preview flow: webhook posted
  `Stratus preview: https://pr-5.apps.49-12-105-22.sslip.io` /
  `Status: building · bf4a2e3`; the build initially stalled because the
  acceptance host was missing `default/stratus-build-cache` (recreated the
  PVC from the chart's build-cache template), then completed cold and the
  comment updated to `Status: ready · bf4a2e3`.
- Preview verified: `/up` 200 with valid TLS, `/` 200 (root Siren status
  page), `/api/version` → `{"laravel":"0.4.0"}`; CI green (Rust + Frontend,
  **96** tests).
- Squash-merged as `2c7a617`; Stratus updated the PR comment to
  `Stratus preview removed.`, preview host returned 404, and the push deploy
  (deployment 27) succeeded. Production verified: `/up` 200, `/` 200,
  `/api/version` → `{"laravel":"0.4.0"}`.
