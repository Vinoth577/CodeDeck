# HANDOFF — resume here in a fresh chat

Read `AGENTS.md` (rules/map) first. This file = current state only.
Updated: 2026-12-18 (M0–M9 and local Rust smoke CLI complete. UI remains frozen
until explicit approval.)

## Where we are

| Step | Area | Status | Doc |
|---|---|---|---|
| 0 | Planning corpus | done: index, A1–A5 + B1–B10 closed, Swiss Console UI/UX plan | `README.md`, `DECISIONS.md`, `docs/design/ui-ux-plan.md` |
| 1 | Project scaffold | done: git repo, 6-crate Rust workspace, Flutter UI (5 targets), bundled Geist + JetBrains Mono, tokens/theme/shell, tests green | `README.md`, `docs/design/ui-ux-plan.md` §3–§5, §7.1 |
| 2 | Phase 0 / M0 — baseline audit + golden fixtures/parity harness | done | `docs/milestones/M0-AUDIT.md`, `DECISIONS.md` Section C |
| 3 | M1 — captcha core + golden corpus | done: 125/125 offline Python parity | `docs/milestones/M1-VALIDATION.md`, `tests/golden/captcha/README.md` |
| 4 | Issue breakdown / milestone plan | done as M0–M8 breakdown | `DECISIONS.md` Section C |
| 5 | M2 — shared HTML/text/partial-response parser port | done: 53/53 Python/Rust parity | `docs/milestones/M2-VALIDATION.md`, `tests/golden/parsers/README.md` |
| 6 | M3 — HTTP + JSF execution core | done: mock-tested retries, POST safety, cookies, cancellation, forms, and paginator payloads | `docs/milestones/M3-VALIDATION.md`, `DECISIONS.md` C12 |
| 7 | M4 — corpus, content search, and refresh | done: bundled corpus, typed content API, reviewed search fixtures, verified snapshot store | `docs/milestones/M4-VALIDATION.md`, `DECISIONS.md` C13 |
| 8 | M5 — local state/storage + product models | done: JSON user-state repository, typed records/settings, streaks, and status-aware search | `docs/milestones/M5-VALIDATION.md`, `DECISIONS.md` C14 |
| 9 | M6 — runtime/jobs + credential/session boundary | done: in-process cancellable job registry, typed event envelopes, zeroized credential abstraction and private desktop file backend | `docs/milestones/M6-VALIDATION.md`, `DECISIONS.md` C15 |
| 10 | M7 — Product API/FFI boundary | done: opaque Rust ProductApi, typed safe errors, path-only captcha entry point, offline integration tests | `docs/milestones/M7-VALIDATION.md`, `DECISIONS.md` C16 |
| 11 | M8 — packaging readiness / cross-platform checks | done on the Linux host: platform/dependency audit and Linux build; other OS builds remain CI/toolchain work | `docs/milestones/M8-VALIDATION.md`, `DECISIONS.md` C6 |
| 12 | M9 — Flutter/Rust bridge foundation | done: pinned FRB 2.13.0 bindings and standalone analyzed `ffig/` package; no UI wiring | `docs/milestones/M9-VALIDATION.md`, `DECISIONS.md` C17 |
| 13 | C18 — Rust validation CLI | done: flag-only local Product API smoke tool with JSON output; no network or credentials | `tools/RUST-CLI.md`, `DECISIONS.md` C18 |

## Next action

M0–M9 and the local Rust validation CLI are complete. The next step is app integration, which needs explicit
approval to resume UI work under C3. Do not perform live site access or real
submissions without operation-specific approval.

## Baseline commands (all verified 2026-12-17)

- Rust: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
- Flutter (SDK at `/home/karthi/flutter/bin`, not on PATH):
  `cd ui && flutter test && flutter analyze && flutter build linux --debug`

## Decisions locked (summary; full list in `DECISIONS.md`)

- 5 targets kept; watch/browser/Playwright dropped on every platform.
- Execution = HTTP against the site editor (no browser).
- Content = bundled corpus + HTTPS tarball refresh (no git binary needed).
- Captcha bitmap decoder; PNG path only across FFI.
- Mobile: Keychain/Keystore storage, store-managed updates.
- Storage JSON → `redb`; no SQLite. In-app non-blocking jobs only.

## Environment

- Source repos: `~/Projects/skillrack-cli`,
  `~/Projects/skillrack-solutions`, `~/Projects/skillrack-captcha-solver`.
- Flutter 3.50.3 / Dart 3.14.3 at `/home/karthi/flutter/bin`; Rust 1.100.1.
- CodeDeck is a git repo on `main`; M1 captcha, M2 shared parsers, M3 HTTP/JSF,
  M4 corpus/search/refresh, M5 local state, M6 runtime/credentials, M7 Product
  API, M8 Linux readiness checks, and M9 generated bridge foundation are
  complete.

## Hard constraints

- Golden parity for the scraping core before any feature work.
- No passwords/cookies in chat/docs/commits.
- One area at a time; confirm before mutating actions.
