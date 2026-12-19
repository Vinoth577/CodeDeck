## Prompt

You are implementing a Flutter UI slice for CodeDeck (Flutter + Rust). Work one slice at a time.

### Read first (do not skip)

- `AGENTS.md`
- `DECISIONS.md` (authoritative on conflicts)
- `FUNCTIONAL-BRIEF.md` (product scope/routes/capability rules)
- `DESIGN-CONCEPT.md` (Zinc Mono Ledger visual tokens/system)
- Screen spec: `<ui/specs/<screen>-spec.md>`
- Reference image/frame: `<attach rough_drafts_ui/...png or Figma node link>`

### Task

Implement only this slice:

• Screen/component: HomeContentLayout (or HomeDashboardGrid)
• Spec section(s): Responsive two-column desktop grid (stats above streak + continue_practice on left, calendar_challenge full-height on right) and single-column mobile vertical stack (stats -> streak -> calendar_challenge -> continue_practice)
• Goal: Build the responsive Home dashboard content container that arranges and aligns the existing stats, streak, continue_practice, and calendar_challenge components across desktop and mobile breakpoints.

DESKTOP:

- Outer Grid (2 Asymmetric Columns, 16px gap): Splits the content area into a ~70% left column and a ~30% right column, aligned at the top and stretching to equal height.
- Left Column (~70% width): Vertical stack (16px gap):
  - Top Row: stats spans 100% of the left column width.
  - Bottom Row: 50% / 50% horizontal split (16px gap) placing streak on the left and continue_practice on the right, stretched to equal height.

- Right Column (~30% width): calendar_challenge fills 100% of the right column width and spans the full combined height of the left column.

MOBILE:
- Single-Column Stack (12px vertical gap): Collapses into one full-width (100%) vertical column, stacking the four components top-to-bottom in this exact order:
1. stats
2. streak
3. calendar_challenge
4. continue_practice

### Hard constraints

- Follow the spec exactly. If the spec is missing a detail needed to implement, stop and ask; do not guess.
- Keep visual tokens/fonts/colors from `DESIGN-CONCEPT.md` / existing `ui/lib/design/*`. No new colors, fonts, gradients, glow, or decorative shadows.
- No fake/sample account data. Unknown values stay `unknown` or an explicit placeholder.
- Do not add routes/screens/controls outside the spec and `FUNCTIONAL-BRIEF.md`.
- Keep changes small and organized; avoid mega-files.

### Required before coding (read-back plan)

Reply with a short plan before editing code:

1. Files you will change/create.
2. Widget/layout changes (map to spec items).
3. States/interactions you will implement now.
4. What you will NOT change (out of scope).
5. How you will verify (tests/render).

Wait for confirmation if anything is ambiguous.

### Implement

- Make the smallest change that satisfies the spec slice.
- Reuse existing widgets/tokens; extract widgets by concern when a file grows.
- Handle the states named in the spec (empty/loading/populated/unknown/error/disabled) — do not leave implicit defaults.

### Verify (required)

Run and report results:

```sh
cd ui
flutter analyze
flutter test
PREVIEW_DIR=/tmp/opencode/codedeck-preview flutter test tool/render_preview_test.dart
```

If a check cannot run, say exactly why.

### Report

- What changed (files + behavior).
- Which acceptance checks from the spec pass.
- Checks run / skipped (with reason).
- What is still TBD / next slice.
- Attach or point to rendered preview PNGs for review.


