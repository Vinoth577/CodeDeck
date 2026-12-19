# HANDOFF — CodeDeck current state

Read `AGENTS.md` first. This file contains current state only; `DECISIONS.md`
owns decisions.

Updated: 2026-12-19.

## Current state

- M0–M9, the local Rust validation CLI, and the Linux bridge startup are
  complete.
- The Flutter UI was removed for a fresh start per `DECISIONS.md` C21: `ui/`
  (implementation, platform scaffolds, fonts/assets, tests, bridge smoke tool)
  and the UI navigation-scope sensor are deleted.
- `ffig/` remains the generated `flutter_rust_bridge` 2.13.0 package;
  `tools/ci.sh ffig` runs `dart pub get` and `dart analyze` on it.
- Rust backend crates, `assets/corpus/bundle.json`, golden fixtures, the local
  validation CLI, and bridge generation remain intact.
- A fresh `ui/` foundation is checked in (2026-12-19): Zinc Mono Ledger
  tokens, theme, bundled Geist + JetBrains Mono fonts, and the single app-wide
  background (`lib/design/background.dart`: canvas + 32px/128px ledger grid).
  No screens, navigation, bridge wiring, or platform scaffolds beyond Linux
  exist yet. `tools/ci.sh ui` and the `ui` CI job now run pub get, format,
  analyze, and tests (12 passing, including token-table/design-doc sync and
  raster checks for 1x/2x hairlines).
- Fresh UI work follows `FUNCTIONAL-BRIEF.md` (screens/routes),
  `DESIGN-CONCEPT.md` (Zinc Mono Ledger + Background, C19), and Section C scope
  (C20/C21).
- Native bridge loaders and packaging for Windows, macOS, Android, and iOS
  remain future work as before.

## Verification and remaining review

- `tools/ci.sh python` passed on 2026-12-19: 9 tests; audit registered 190
  fixtures (captcha 125, parsers 53, search 12); parity comparisons 0.
- `tools/ci.sh rust` passed: fmt, clippy `-D warnings`, and workspace tests.
- `tools/ci.sh ffig` passed: `dart pub get` and `dart analyze`, no issues.
- `tools/ci.sh ffig-freshness` skipped: `flutter_rust_bridge_codegen` and
  `cargo-expand` are not installed on this host.
- `tools/ci.sh ui` passed on 2026-12-19: pub get, format check, analyze clean,
  12 tests. `flutter build linux --debug` succeeded; the live Linux app was
  captured at 1440x900 dark and matched the rendered background.
- Visual review: background only, pending approval before screens are built.

## Next action

Build the persistent app shell and Home screen only, following the composition
and responsive behavior in `DECISIONS.md` C22 and the visual system in
`DESIGN-CONCEPT.md`. Keep the seven-day calendar and Today's Challenge in one
card; date-specific challenges remain unavailable until implemented. Do not
implement other pages in this slice or perform live site access or real
submissions without operation-specific approval.

## Sources of truth

- Rules and design-source boundaries: `AGENTS.md`
- Decisions and milestone scope: `DECISIONS.md`
- Functional contract: `FUNCTIONAL-BRIEF.md`
- Visual contract and approved Figma link: `DESIGN-CONCEPT.md`
