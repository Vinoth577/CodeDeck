# HANDOFF — resume here in a fresh chat

Read `AGENTS.md` (rules/map) first. This file = current state only.
Updated: 2026-12-17 (project initiated: git repo, Rust workspace, Flutter app
with Swiss Console theme + responsive shell; baseline tests/builds pass.)

## Where we are

| Step | Area | Status | Doc |
|---|---|---|---|
| 0 | Planning corpus | done: index, A1–A5 + B1–B10 closed, Swiss Console UI/UX plan | `README.md`, `DECISIONS.md`, `ui-ux-plan.md` |
| 1 | Project scaffold | done: git repo, 6-crate Rust workspace, Flutter UI (5 targets), bundled Geist + JetBrains Mono, tokens/theme/shell, tests green | `README.md`, `ui-ux-plan.md` §3–§5, §7.1 |
| 2 | Phase 0 golden fixtures + parity harness | **next** | `tests/golden/README.md`, `DECISIONS.md` B4/B5 |
| 3 | Issue breakdown / milestone plan | not started | this file |

## Immediate next action

Start Phase 0: build the golden fixture corpus and the Python↔Rust parity
harness before feature work:

1. Captcha corpus (B5): 2 embedded real samples + harvested real captchas
   (Python solver as oracle) + synthetic glyph combos → `tests/golden/captcha/`
   with manifest; Rust `codedeck-captcha` matches on all and abstains identically.
2. Parser fixtures + ports (`codedeck-parsers`) from `skillrack-cli` HTML/XML
   and `query_problems.py` golden search queries (B4).
3. Confirm the Python reference still passes `uvx ruff check` / tests.

Wait for user confirmation of the Phase 0 start before live probing skillrack.com.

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
