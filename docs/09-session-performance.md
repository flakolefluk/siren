# Session performance and harness hygiene

> Siren loops run as fresh OpenCode sessions. The repository is the only
> memory between iterations; `docs/08-current-state.md` is the handoff.

## Context budget

Check context usage **before** starting a loop, not after a failure. OpenCode
records every request's tokens in its local SQLite DB:

```sh
sqlite3 ~/.local/share/opencode/opencode.db \
  "select data from session_message where session_id='$OPENCODE_SESSION_ID'" |
python3 -c '
import sys, json
ctx = [d["tokens"]["input"] + d["tokens"]["cache"]["read"] + d["tokens"]["cache"]["write"]
       for d in map(json.loads, filter(str.strip, sys.stdin)) if d.get("tokens")]
print(f"context: {ctx[-1]:,} tokens")'
```

The model window for the default agent is **1,000,000 tokens**. The **75% stop
line is 750,000 tokens** — stop at or above 750k, not 562,500. The counter
reports the last completed request; treat it as a lower bound.

Also watch the **message count**. Past ~3,000 messages the client is slow to
load and render even when context is small, and only a new session fixes that.

## Standing rules

- **One session per pass.** Start each pass in a fresh session. Read
  `AGENTS.md`, `docs/08-current-state.md`, and this file first.
- **Under 750,000** — start the next loop.
- **At or over 750,000** — do not start another loop. Write in-flight work,
  verification status, disk, and the next candidate to
  `docs/08-current-state.md`, compact if available, then resume from the
  handoff.
- **One loop per iteration.** Pick one candidate, ship it end-to-end with
  tests and docs, commit, update `docs/08-current-state.md`, and stop.
- **Batch pushes.** Commit each loop; push at a milestone (a finished loop
  with its docs) rather than every commit. Docs-only commits ride along with
  the next code push. Check CI once at the milestone.
- **Small handoffs.** Keep `docs/08-current-state.md` a checkpoint, not a
  diary. Put detailed per-loop evidence in `docs/07-verification-log.md`.

## Disk and build hygiene

- Check `df -h /` before large builds. The local machine is tight; the
  repository's `.cargo/config.toml` uses the shared Cargo build directory at
  `~/.cargo/build/laravel-rust` and `target/` is normally a few hundred MB.
- Do not leave extra `CARGO_TARGET_DIR` directories or temporary build
  artifacts around. Remove throwaway databases, containers, previews, and
  temporary files after verification.
- Local dev expects Postgres 17 + pgvector on `127.0.0.1:5434` and Redis on
  `127.0.0.1:6380` (see `README.md` and `.env.example`). The tests refresh
  the configured test database; keep it reachable before running `cargo test`.
- Long-lived local services started for a loop should be detached with
  `nohup ... >/tmp/<name>.log 2>&1 &` (or run in the harness background only
  when that is intentional); stop and clean them up when done.
- Stratus builds and previews happen on the acceptance host, not locally.
  Keep Stratus host disk and the build cache PVC in mind when debugging a
  stuck preview (see `docs/08-current-state.md` → Gotchas).

## Diagnostics

If turns feel slow, check the context curve and `opencode.db` health:

```sh
cd ~/.local/share/opencode
sqlite3 opencode.db "pragma page_count; pragma page_size; pragma freelist_count;"
ls -lh opencode.db
du -sh /private/var/folders/*/*/T/opencode/* 2>/dev/null | sort -h | tail
```

Dead-page ratio above ~20% is worth a `VACUUM` (needs ~2× live size in free
disk). Delete stale temp build directories; never delete the repo's handoff
docs.
