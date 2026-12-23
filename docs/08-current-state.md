# Current state and session handoff

> Snapshot: **2026-12-22** (loop 5). Siren app + Stratus dogfood environment.
> This file is the source of truth for resuming work after a context
> compaction or a machine restart.
>
> **Compaction handoff:** `main` is clean at the loop-5 commit; Siren runs
> **Laravel Rust 0.4.0** with the default team status page at `/` (and
> explicit `/{team}` pages). Production on Stratus is deployment 27
> (`siren:manual-27`, commit `2c7a617`) at
> `https://production.apps.49-12-105-22.sslip.io`; `/up` 200, `/` 200,
> `/api/version` → `{"laravel":"0.4.0"}`. CI is green on `2c7a617` (Rust +
> Frontend, **96** Rust tests); loop 3 added Sentry forwarding, loop 4 added
> `tests/framework_contract.rs`, and loop 5 added a swappable `Embedder`
> provider seam (`EMBEDDING_PROVIDER`, default `local`) plus a 12-incident /
> 20-query hand-labeled relevance fixture and harness, bringing the local
> suite to **108** tests. Sentry is optional: set `SENTRY_DSN` to enable
> errors/logs/traces, unset/empty is a no-op, and tests force it empty. Local
> snapshot clears Cargo incremental cache); `target/` ~237 MB plus the shared Cargo build dir. **Next candidate:**
> reconnect-after-deploy + SSE comparison (live Stratus preview). No in-flight
> work.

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
  application `siren`, environment `production`, image `siren:manual-27`.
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

Unblocked, pick one per loop:

1. **Reconnect-after-deploy + SSE comparison (Phase 0 E5 residual).** Verify
   Reverb reconnect after a deploy and compare the public SSE fallback with
   Reverb on a live Stratus preview; record results in `docs/07` and update
   `docs/phase-0-checklist.md`/`docs/mvp-checklist.md`.
2. **100k incident search benchmark.** Seed/import 100k incidents locally
   with pgvector, measure index build and keyword/semantic/hybrid latency,
   and record the numbers (local Postgres; check disk first).

Blocked / needs decision or external credentials:

- SQS/Cloud 10k fan-out benchmark (AWS/SQS credentials).
- Resend provider-level duplicate suppression (verified domain + API key).
- Live real-embedding relevance evaluation (provider choice + API key).
- Sustained 1k/5k RPS load comparison on a dedicated host/preview (do not
  saturate the shared acceptance host; coordinate a load-test window).
- Post-beta backlog (custom domains/TLS, multiple status pages per team,
  Slack/PagerDuty/Datadog integrations, billing, AI drafting) — see
  `docs/project-plan.md` §3.3; do not start without an owner decision.

## Gotchas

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
