# AGENTS.md — CodeDeck

CodeDeck = cross-platform redesign of `skillrack-cli`: **Flutter UI + Rust core**
over `flutter_rust_bridge`. Targets: **Windows, Linux, macOS, Android, iOS**.
Execution is pure HTTP against the site's real editor; content works offline.

## Read order (token-saving)

1. `HANDOFF.md` — current state + next action only.
2. `DECISIONS.md` — authoritative decisions (A: conflicts, B: gaps).
3. `docs/design/ui-ux-plan.md` — the one area doc for the task (tokens, screens, API).
4. `README.md` index. Historical audit docs (`docs/audits/migration-blueprint.md`,
   `docs/audits/red-team-*.md`) only when background is genuinely needed.

## Golden rules

1. One step at a time; ~90–99% verified before advancing.
2. Evidence over assumption — verify in code/docs/live probe before claiming.
3. No secrets in repo/chat/commits (passwords, cookies, tokens).
4. Ask before destructive/irreversible actions (deleting, submitting a real
   solution, changing account state).
5. Small honest docs; include payloads/ids needed to redo the work.
6. Don't dump everything in AGENTS.md: rules + pointers here, detail in docs.
7. `DECISIONS.md` wins when documents disagree; record a decision there
   instead of re-litigating it in chat.
8. **No watch/browser/Playwright on any platform** (decided) — never
   reintroduce it.
9. UI is **Swiss Console**: flat, hairline borders, zero blur/glass/shadow, one
   green accent, Geist + JetBrains Mono.
10. **Backend-first during M0–M8:** do not modify `ui/` except where strictly
    required to keep the project compiling; UI work resumes only on explicit
    approval (`DECISIONS.md` Section C).

## Architecture (short)

- Monorepo: `crates/{core,http,parsers,captcha,crawl,runtime}`, `ui/` (Flutter),
  `ffig/` (generated bindings), `tests/golden/`, `tools/` (parity harness).
- Three planes: **content** (local corpus + HTTPS refresh), **execution** (HTTP
  JSF flow to the site editor), **captcha** (bitmap decoder, path-only across FFI).
- Long work = event streams (`RunEvent`, `CrawlEvent`, `SyncEvent`, `JobEvent`)
  with cancellation tokens; no blocking sleeps in the FFI path.
- Mobile gate: no subprocess, symlink, `keyring`, Playwright or Pillow; pure-Rust
  deps; `reqwest` with `rustls-tls` only (no `openssl-sys`/`native-tls`).
- Storage: JSON → `redb` (pure Rust). SQLite is not used.

## Code quality

- **Rust:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`.
  No dead code; errors as types (`thiserror`), no `unwrap`/`expect` on fallible
  paths; no one-use wrapper layers.
- **Flutter/Dart:** `dart format`, `flutter analyze`, `flutter test`. Widgets
  split by concern; no mega-files.
- **Python (reference CLI / scripts):** `uvx ruff check`, `uvx vulture`, tests.
- No duplicate boilerplate; centralize brittle ids/URLs/timeouts as named
  constants (never change live-verified values); never swallow exceptions
  silently; ≤ ~100 cols; one statement per line.

## Working loop

1. Read the one relevant doc.
2. Probe/verify (read-only first).
3. Update docs with evidence.
4. Implement + offline tests; live-verify read-only before any mutating run.
5. Report; wait for confirmation before the next area.
