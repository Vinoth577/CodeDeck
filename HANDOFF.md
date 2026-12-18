# HANDOFF — CodeDeck current state

Read `AGENTS.md` first. This file contains current state only; `DECISIONS.md`
owns decisions.

Updated: 2026-12-18.

## Current state

- M0–M9, the local Rust validation CLI, and the Linux bridge startup are
  complete.
- M10 Practice uses the approved Zinc Mono Ledger direction and is the app's
  launch destination. Today still opens the earlier Home screen; other
  destinations are placeholders.
- Linux Practice search reads the bundled corpus offline. The UI reports
  account status as `unknown`; live account actions are not connected.
- Native bridge loading is Linux-only. Windows, macOS, Android, and iOS loaders
  remain future work.
- No external design assets or UI libraries were needed; Geist and JetBrains
  Mono are already bundled.
- Repository audit found one active visual brief and no old design exports.

## Why the old screen appeared

The earlier M10 Step 1 only connected Flutter to the Rust bridge. It did not
implement the new visual design or change the old Home screen's launch route.
The screenshot showed Today/Home, while the approved Figma frame is Practice.
The earlier handoff mixed historical receipts with current status, which made
the planned UI work look completed. The launch route is now Practice; keep
bridge integration and visual implementation as separate milestones in future
status reports.

## Verification and remaining review

- `tools/ci.sh flutter` passed: 9 UI tests, analysis, Linux debug build, bridge
  smoke search (18 results including problem `10167`), and `ffig` analysis.
- `bash -n tools/ci.sh` and `git diff --check` passed.
- Visual review against the approved Figma frame is still pending: the previous
  Xvfb screenshot attempt was blank.
- Figma MCP access hit its plan call limit, so this session could not inspect or
  remove additional pages in the Figma file. The repository refers only to the
  approved Practice frame.

## Next action

Complete a reliable visual review of the Linux Practice screen against the
approved frame. Then continue the next M10 scope from `DECISIONS.md` Section C,
one area at a time. Do not perform live site access or real submissions without
operation-specific approval.

## Sources of truth

- Rules and design-source boundaries: `AGENTS.md`
- Decisions and milestone scope: `DECISIONS.md`
- Functional contract: `FUNCTIONAL-BRIEF.md`
- Visual contract and approved Figma link: `DESIGN-CONCEPT.md`
