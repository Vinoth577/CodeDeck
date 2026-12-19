# Screen spec: <Screen name>

> Copy this file to `ui/specs/<screen>-spec.md` and fill it in.
> Keep it concrete. If something is unknown, write `TBD` — do not guess.

## Meta

- **Status:** draft | in review | approved | implemented
- **Owner:** <name>
- **Related decisions:** C?? / none (see `../../DECISIONS.md`)
- **Functional scope:** <link to the relevant `../../FUNCTIONAL-BRIEF.md` section>
- **Visual system:** `../../DESIGN-CONCEPT.md` (Zinc Mono Ledger; do not restate tokens)
- **References:** <Figma node/link> | <rough_drafts_ui/...png/svg> | <screenshot>
- **Target platforms:** desktop + phone (and others if relevant)

## Goal

One sentence: what this screen lets the user do / understand.

## Out of scope

- 
- 

## Layout

Describe the structure, not just appearance. Include measurements where they matter.

### Desktop (>= 1200px / use CodeDeckLayout breakpoints)

- Regions (top -> bottom / left -> right):
  1. 
- Sizes/constraints: max width, rail width collapsed/expanded, padding, gaps
- Scroll behavior: what scrolls, what stays fixed

### Mobile / narrow (< 1200px)

- What stacks/collapses/hides/replaces:
- Navigation pattern:
- Touch targets / spacing notes:

## Components (top -> bottom)

For each component, define content, layout, and behavior.

### 1. <Component name>

- **Purpose:**
- **Content (exact):** labels, headings, placeholder copy, icons
- **Layout:** alignment, spacing, min/max size
- **Data shown:** field -> source (or `placeholder` / `unknown` until wired)
- **Actions:** click/tap/hover/focus/key -> result
- **States:** see State matrix
- **Notes / do not:** 

### 2. <Component name>

...

## State matrix

Cover every state the UI can be in. "Looks fine" is not a state.

| Component | Empty / first-run | Loading | Populated | Partial / unknown | Error | Disabled |
|---|---|---|---|---|---|---|
|  |  |  |  |  |  |  |
|  |  |  |  |  |  |  |

Rules:
- Use real/allowed data only; no fake account numbers/names.
- Status must be readable as text (not color/icon only).
- Disabled controls must say why (capability honesty).

## Interactions

| Trigger | Precondition | Expected result | Out of scope / no-op |
|---|---|---|---|
|  |  |  |  |

Include keyboard/focus behavior where relevant.

## Content & data rules

- Copy (exact strings / tone constraints):
- Formatting (dates, numbers, IDs, casing):
- Empty-state messages:
- Data that must NOT be invented:

## Responsive / accessibility

- Breakpoints:
- Keyboard/focus order:
- Contrast/text-size notes (tokens already define baseline):
- Touch target minimum:
- Motion (if any): 

## Acceptance checks (must pass)

Write checks an agent can verify by reading code, running tests, or inspecting a render.

- [ ] 
- [ ] 
- [ ] 
- [ ] No fake/sample account data; unknown values shown as `unknown` or explicit placeholder.
- [ ] Matches visual system in `../../DESIGN-CONCEPT.md` (no new colors/fonts/shadows).
- [ ] In-scope per `../../FUNCTIONAL-BRIEF.md`; no new routes/screens without decision.

## Verification evidence

- [ ] `flutter analyze`
- [ ] `flutter test`
- [ ] Preview render reviewed: `PREVIEW_DIR=/tmp/codedeck-preview flutter test tool/render_preview_test.dart`
- [ ] Screenshot/preview compared to reference (attach paths):
- [ ] Notes / known gaps:
