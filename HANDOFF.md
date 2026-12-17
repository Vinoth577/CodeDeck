# HANDOFF — resume here in a fresh chat

Read `AGENTS.md` (rules/map) first. This file = current state only.
Updated: 2026-12-17 (M0–M8 backend milestone plan reconciled in DECISIONS.md
Section C; UI frozen until approval; next = M0 after go-ahead. Earlier:
project initiated with git repo, Rust workspace, Flutter Swiss Console baseline.)

## Where we are

| Step | Area | Status | Doc |
|---|---|---|---|
| 0 | Planning corpus | done: index, A1–A5 + B1–B10 closed, Swiss Console UI/UX plan | `README.md`, `DECISIONS.md`, `ui-ux-plan.md` |
| 1 | Project scaffold | done: git repo, 6-crate Rust workspace, Flutter UI (5 targets), bundled Geist + JetBrains Mono, tokens/theme/shell, tests green | `README.md`, `ui-ux-plan.md` §3–§5, §7.1 |
| 2 | Phase 0 / M0 — baseline audit + golden fixtures/parity harness | **next** | `DECISIONS.md` Section C, `tests/golden/README.md` |
| 3 | Issue breakdown / milestone plan | done as M0–M8 breakdown | `DECISIONS.md` Section C |

## Immediate next action

Awaiting user go-ahead to start **M0 only**: baseline audit of the workspace and
reference repos, then set up `tests/golden/` + `tools/` parity harness and report
the M0 contract/acceptance checklist. Do not implement M1 until user confirms.
Milestone definitions and scope reconciliation live in `DECISIONS.md` Section C.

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
- CodeDeck is a git repo on `main`; scaffold only — no scraping logic yet.

## Hard constraints

- Golden parity for the scraping core before any feature work.
- No passwords/cookies in chat/docs/commits.
- One area at a time; confirm before mutating actions.
