# Verification log

> Per-loop verification record for Siren. Loop numbers also appear in
> `docs/08-current-state.md` and `docs/19-verification-index.md`. Keep each
> entry short: what shipped, how it was verified, and any follow-up.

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
