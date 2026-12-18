# HANDOFF — resume here in a fresh chat

Read `AGENTS.md` (rules/map) first. This file = current state only.
Updated: 2026-12-18 (M0–M9 and local Rust smoke CLI complete; former `docs/`
tree removed at maintainer request. Zinc Mono Ledger selected; M10 Practice UI
integration approved and next.)

## Where we are

| Step | Area | Status | Doc |
|---|---|---|---|
| 0 | Planning corpus | done: index, A1–A5 + B1–B10 closed; old Swiss Console plans (`docs/design/`) removed 2026-12-18 and distilled into the two root briefs | `README.md`, `DECISIONS.md`, `FUNCTIONAL-BRIEF.md`, `DESIGN-CONCEPT.md` |
| 1 | Project scaffold | done: git repo, 6-crate Rust workspace, Flutter UI (5 targets), bundled Geist + JetBrains Mono, tokens/theme/shell, tests green (current UI awaits the approved M10 redesign integration) | `README.md`, `FUNCTIONAL-BRIEF.md`, `DESIGN-CONCEPT.md` |
| 2 | Phase 0 / M0 — baseline audit + golden fixtures/parity harness | done | `DECISIONS.md` Section C |
| 3 | M1 — captcha core + golden corpus | done: 125/125 offline Python parity | `tests/golden/captcha/README.md`, `DECISIONS.md` C10 |
| 4 | Issue breakdown / milestone plan | done as M0–M8 breakdown | `DECISIONS.md` Section C |
| 5 | M2 — shared HTML/text/partial-response parser port | done: 53/53 Python/Rust parity | `tests/golden/parsers/README.md`, `DECISIONS.md` C11 |
| 6 | M3 — HTTP + JSF execution core | done: mock-tested retries, POST safety, cookies, cancellation, forms, and paginator payloads | `DECISIONS.md` C12 |
| 7 | M4 — corpus, content search, and refresh | done: bundled corpus, typed content API, reviewed search fixtures, verified snapshot store | `DECISIONS.md` C13 |
| 8 | M5 — local state/storage + product models | done: JSON user-state repository, typed records/settings, streaks, and status-aware search | `DECISIONS.md` C14 |
| 9 | M6 — runtime/jobs + credential/session boundary | done: in-process cancellable job registry, typed event envelopes, zeroized credential abstraction and private desktop file backend | `DECISIONS.md` C15 |
| 10 | M7 — Product API/FFI boundary | done: opaque Rust ProductApi, typed safe errors, path-only captcha entry point, offline integration tests | `DECISIONS.md` C16 |
| 11 | M8 — packaging readiness / cross-platform checks | done on the Linux host: platform/dependency audit and Linux build; other OS builds remain CI/toolchain work | `DECISIONS.md` C6 |
| 12 | M9 — Flutter/Rust bridge foundation | done: pinned FRB 2.13.0 bindings and standalone analyzed `ffig/` package; no UI wiring | `DECISIONS.md` C17 |
| 13 | C18 — Rust validation CLI | done: flag-only local Product API smoke tool with JSON output; no network or credentials | `tools/RUST-CLI.md`, `DECISIONS.md` C18 |
| 14 | Docs cleanup | done: former `docs/` tree (design plans, milestones, audits, harness, research) removed 2026-12-18 at maintainer request; contracts distilled into root briefs | `AGENTS.md`, `README.md`, this file |

## Next action

M0–M9 and the local Rust validation CLI are complete. M10 is approved: integrate
the dark desktop Practice reference into Flutter, starting with offline search
and the current bridge capabilities. Do not perform live site access or real
submissions without operation-specific approval.

## Figma redesign receipt — 2026-12-18

- User selected and approved **Zinc Mono Ledger**; it is the single visual
  direction in `DESIGN-CONCEPT.md`. Older UI/UX plans are not active.
- Created [CodeDeck — Zinc Mono Ledger](https://www.figma.com/design/SPlD8AMcI2Kt2ht6av6ify)
  with the first editable dark desktop Practice screen (1440×1000), local
  corpus/offline messaging, problem status words, and keyboard search access.
- Visual review corrected clipped footer content and wrapped navigation/result
  labels. Structural check: 139 editable descendants, 13 local color variables,
  Geist + JetBrains Mono, and no flattened UI image. Flutter files unchanged.
- The second page, `02 · Practice · shadcn/ui`, is an unselected comparison and
  is not part of the approved direction.
- No external assets were needed: the selected screen has no image assets and
  both font families are already bundled in `ui/`.
- M10 Practice UI integration is approved; no Flutter implementation has
  started yet. Live account actions remain separately gated.

Harness follow-ups are complete: CI skeleton and `ffig/` freshness check are
in place (receipt below).

## Harness receipt — 2026-12-18

- Added `tools/ci.sh` (rust/python/flutter sensor subcommands) and
  `.github/workflows/ci.yml` (GitHub Actions calls the script; forge-agnostic).
- Verified locally: `tools/ci.sh rust` (62 tests), `tools/ci.sh python`
  (9 tests + 190 golden fixtures audited), `tools/ci.sh flutter` (`ui` 7 tests
  + analyze; `ffig` analyze).
- Added `tools/check_bridge_freshness.sh` and `tools/ci.sh ffig-freshness`:
  copies the worktree to a scratch directory, regenerates via
  `tools/generate_bridge.sh`, and fails if `crates/runtime/src/frb_generated.rs`
  or `ffig/lib/src/rust/` differs. Added a matching GitHub Actions job that
  installs pinned generator 2.13.0 + cargo-expand 1.0.130.
- The generator is not installed on this host, so the real regeneration was not
  run. Sensor behavior verified with a fake generator: clean exit 0 with zero
  output; stale Dart and stale Rust changes exit 1 with a diff; missing
  generator exits 1 with a clear message. No `ui/` or design files changed.

## Audit receipt — 2026-12-18

- Rust sensors passed: format, clippy, and all workspace tests (62 tests).
- Python sensors passed: 9 harness tests and audit of all 190 registered golden
  fixtures. Flutter sensors passed: 7 UI tests, UI analysis, and `ffig` analysis.
- `git diff --check`, shell syntax checks, and local-link/reference scan passed.
- `tools/ci.sh ffig-freshness` could not regenerate because
  `flutter_rust_bridge_codegen` 2.13.0 is not installed on this host; CI installs
  the pinned generator and `cargo-expand` before running this sensor.
- M10 UI code remains unchanged; its implementation is the next approved step.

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
- Docs: no `docs/` tree (removed 2026-12-18). Contracts live in repo-root
  `FUNCTIONAL-BRIEF.md` + `DESIGN-CONCEPT.md`; decisions in `DECISIONS.md`;
  state in this file.
- CodeDeck is a git repo on `main`; M1 captcha, M2 shared parsers, M3 HTTP/JSF,
  M4 corpus/search/refresh, M5 local state, M6 runtime/credentials, M7 Product
  API, M8 Linux readiness checks, and M9 generated bridge foundation are
  complete.

## Hard constraints

- Golden parity for the scraping core before any feature work.
- No passwords/cookies in chat/commits.
- One area at a time; confirm before mutating actions.
