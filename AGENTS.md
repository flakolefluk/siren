# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets -- -D warnings`
- Format Rust: `cargo fmt --check` (apply with `cargo fmt`)
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.

## Working in loops

Siren advances in short vertical loops. Unless the user says stop, keep taking
the next highest-value unblocked item and finish it end-to-end.

Each loop:

1. **Orient** — read `docs/08-current-state.md` and
   `docs/09-session-performance.md` first. Check `git status`, recent commits,
   CI, disk (`df -h /`), and the local Postgres/Redis or Stratus environment.
2. **Pick one slice** — choose exactly ONE unblocked candidate from
   **Next loop candidates** in `docs/08-current-state.md`. Skip anything under
   Blocked or awaiting a decision. Prefer a user-visible capability or a
   clearly missing MVP item over a refactor.
3. **Implement** — follow the conventions above and match sibling code. Load
   the relevant `.agents/skills/` skill first; consult the installed
   Laravel Rust docs for the exact version (`Cargo.toml`) instead of guessing.
4. **Test** — add or update focused HTTP feature tests and direct tests for
   jobs/listeners/workflows/scheduled logic. Run:
   `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`, `npm run types:check`, `npm run check`, and `npm run build`
   when frontend assets change.
5. **Verify live when user-visible** — use `curl` against local `laravel dev`
   or a Stratus preview/production deployment (`/up`, `/`, the changed route,
   and logs). Unit tests alone are not acceptance. Clean up throwaway
   databases, previews, and temp files afterwards.
6. **Update docs in the same loop** — `docs/07-verification-log.md` (what
   shipped and verification output), `docs/08-current-state.md` (handoff and
   next candidate), and `docs/mvp-checklist.md` / `README.md` /
   `docs/operations.md` when status or behavior changes. Update
   `docs/19-verification-index.md` for new loop entries.
7. **Clean up** — delete test resources, temporary previews, and extra build
   directories; confirm disk headroom and a clean `git status`.
8. **Close the loop** — commit the loop. Do not push unless it is a milestone
   or the user asked; docs-only commits ride along with the next code push.
   Summarize what shipped, verification output, test counts, disk, and the
   next candidate. Stop after one loop.

### Context budget

Check context usage **before** starting a loop, not after a failure. See
`docs/09-session-performance.md` for the diagnostic command. The model window
for the default agent is **1,000,000 tokens**; the **75% stop line is
750,000 tokens**.

- **Under 750,000** — start the next loop.
- **At or over 750,000** — do not start another loop. Write in-flight work,
  verification status, disk, and the next candidate to
  `docs/08-current-state.md`, compact if the harness gives you a compaction
  action, then re-read the handoff and resume.
- **One session per pass.** Start each pass in a fresh session; the handoff in
  `docs/08-current-state.md` is the only state that crosses the boundary.
  Also watch message count: past ~3,000 messages the client gets slow even
  when context is small; a new session fixes that.

Disk discipline (the machine is tight):

- Check `df -h /` before large builds. The repo uses the shared Cargo build
  dir in `.cargo/config.toml`; `target/` is normally a few hundred MB. Do not
  leave extra `CARGO_TARGET_DIR`s or temp build artifacts behind.
- Keep local Postgres/Redis containers for dev only; remove throwaway
  databases and temporary files when the loop ends.
- Stratus builds/previews run on the acceptance host; do not assume a preview
  is broken while its build Job is still running. See the build-cache gotcha
  in `docs/08-current-state.md`.

Operational gotchas:

- Local tests need Postgres 17 + pgvector reachable at `DATABASE_URL` (see
  `.env` / `README.md`); the test harness refreshes the configured database.
- Stratus PR previews are automatic through the GitHub webhook; the PR
  comment updates `building` → `ready` / `failed`, and merges remove the
  preview. Pushing to `main` triggers a production deploy.
- Never commit `.env`, tokens, or secrets. On the dev machine the Stratus
  host token (if present) lives at `/tmp/stratus-host-token`; do not print it.
- Before a context compaction, write pending state to
  `docs/08-current-state.md`. On resume, read it before touching the repo or
  the Stratus environment.

## Key documents

- `docs/README.md` — documentation index and historical Phase 0 overview.
- `docs/project-plan.md` — product thesis, MVP scope, milestones, post-beta backlog.
- `docs/mvp-checklist.md` — live MVP scope tracker.
- `docs/operations.md` — deploy, observability, backups, incident checklist.
- `docs/phase-0-checklist.md` / `docs/phase-0-report.md` — historical Phase 0
  spike evidence (snapshot; current status is `docs/08-current-state.md`).
- `docs/07-verification-log.md` — per-loop verification record.
- `docs/08-current-state.md` — authoritative checkpoint, resume checklist,
  next loop candidates, gotchas.
- `docs/09-session-performance.md` — context budget and harness hygiene.
- `docs/19-verification-index.md` — loop-to-line index.
