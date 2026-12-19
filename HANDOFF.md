# HANDOFF — CodeDeck current state

Read `AGENTS.md` first. This file contains current state only; `DECISIONS.md`
owns decisions.

Updated: 2026-12-19.

## Current state

- M0–M9, the local Rust validation CLI, and the Linux bridge startup are
  complete.
- M10 Practice uses the approved Zinc Mono Ledger direction and is the app's
  launch destination. Today still opens the earlier Home screen; other
  destinations are placeholders.
- Sidebar destinations follow the planned entry points currently surfaced in
  the shell: Today, Practice, and Progress. Solutions is a Problem detail tab,
  not a destination. There is no Job centre screen in the product plan.
- Each workspace destination now maps to a section in `FUNCTIONAL-BRIEF.md`;
  `tools/ci.sh flutter` enforces this boundary.
- Linux Practice search reads the bundled corpus offline. The UI reports
  account status as `unknown`; live account actions are not connected.
- Native bridge loading is Linux-only. Windows, macOS, Android, and iOS loaders
  remain future work.
- No external design assets or UI libraries were needed; Geist and JetBrains
  Mono are already bundled.
- Repository audit found one active visual brief and no old design exports.
- The historical UI/UX plan is archived at `docs/design/archive/ui-ux-plan.md`;
  current product and visual briefs remain authoritative.

## Why the old screen appeared

The earlier M10 Step 1 only connected Flutter to the Rust bridge. It did not
implement the new visual design or change the old Home screen's launch route.
The screenshot showed Today/Home, while the approved Figma frame is Practice.
The earlier handoff mixed historical receipts with current status, which made
the planned UI work look completed. The launch route is now Practice; keep
bridge integration and visual implementation as separate milestones in future
status reports. The sidebar copied Solutions and Job centre from the Figma
frame, but neither is a workspace destination in the current screen plan. Both
are removed from Flutter navigation; Solutions remains a Problem detail tab.
C20 keeps run progress/results and ambient status without a Job centre
destination. The functional brief controls routes; Figma guides appearance.

## Verification and remaining review

- `tools/ci.sh flutter` passed on 2026-12-19: 9 UI tests, analysis, Linux debug
  build, bridge smoke search (18 results including problem `10167`), and `ffig`
  analysis; the navigation scope guard passed.
- `tools/ci.sh python` passed: 15 tests and audit of 190 registered fixtures.
  Ruff, `bash -n tools/ci.sh`, and `git diff --check` passed.
- Visual review against the approved Figma frame is still pending: the previous
  Xvfb screenshot attempt was blank.
- The unplanned Solutions and Job centre destinations were removed from the
  Flutter navigation and footer. Figma MCP hit its plan call limit, so the
  outdated Figma navigation could not be edited in this session.

## Next action

When Figma MCP access is available, update the Practice frame navigation to
match the functional screen plan, then complete a reliable visual review of the
Linux screen. Continue the next M10 scope from `DECISIONS.md` Section C, one
area at a time. Do not perform live site access or real submissions without
operation-specific approval.

## Sources of truth

- Rules and design-source boundaries: `AGENTS.md`
- Decisions and milestone scope: `DECISIONS.md`
- Functional contract: `FUNCTIONAL-BRIEF.md`
- Visual contract and approved Figma link: `DESIGN-CONCEPT.md`
