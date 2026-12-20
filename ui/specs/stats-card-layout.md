## Prompt
You are implementing a Flutter UI slice for CodeDeck (Flutter + Rust). Work one slice at a time.

### Read first (do not skip)

- `AGENTS.md`
- `DECISIONS.md` (authoritative on conflicts)
- `FUNCTIONAL-BRIEF.md` (product scope/routes/capability rules)
- `DESIGN-CONCEPT.md` (Zinc Mono Ledger visual tokens/system)
- Screen spec: `<ui/specs/<screen>-spec.md>`

### Task

Implement only this slice:

- **component:** `Stats`
- **Goal:** `Implement the stats card/component for the home screen but in sperrate directory to import and use`

- drafted image at /home/karthi/Projects/CodeDeck/rough_drafts_ui/stats_desktop.jpg
              and  /home/karthi/Projects/CodeDeck/rough_drafts_ui/stats_mobile.jpg
- stats card/component shows three things SOLVED, ATTEMPTED, ACCURACY evenly distance sperrated 
- and its have title STATS.
- the card have color #09090B
- the SOLVED/ATEMPTED/ACCURACY have color #101012 (that inner boxes of the STATS card)

SOLVED:
- Header: Small circle-checkmark outline icon next to uppercase "SOLVED" at left. 
- Main Metric: Large, bold white (#FAFAFA) number "0(if not yet started)".
- Breakdown Text: Small muted gray (#A1A1AA) text reading "Easy 0 · Med 0 · Hard 0".
- Progress Bar: Thin horizontal bar with rounded outer ends and small gaps, colored in muted emerald green (#245B49), slate blue (#294775), and warm amber-brown (#7C4A21).

ATTEMPTED:
- Header: Uppercase "ATTEMPTED" label at the top left.
- Main Metric: Large, bold, white (#FFFFFF) number ("0").
- Status Pill: Small rounded pill badge containing text reading "+12 this week" , nothing if no progress. 

ACCURACY:
- Header Label: Uppercase "ACCURACY" text at the top left
- Main Metric: Large, bold, pure white (#FFFFFF) percentage ("0.0%").
- Trend Badge: Dark emerald-tinted pill badge (#142E25) with a small upward arrow and bright emerald green (#34D399) text reading "↑ +2.4%" "neutral for nothing" and "red for negative"

GENERAL:
Layout & Spacing: Equal-width cards arranged side-by-side in a 3-column grid with consistent internal padding and left-aligned vertical stacking.

MOBILE:
• Grid Switch: Changes from a 3-column desktop row (grid-cols-3) to a 2-row asymmetric mobile grid (grid-cols-2).
• Top Row (Full Width): The SOLVED sub-card spans both columns (col-span-2) so the breakdown text and segmented progress bar stay wide without wrapping.
• Bottom Row (Split): ATTEMPTED and ACCURACY sit side-by-side (1fr 1fr) directly underneath at 50% width each.
- Tighter Spacing: Outer container padding and inner grid gaps tighten (~12px–16px), and primary metric font sizes scale down slightly while keeping all card styles, borders, and colors identical.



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

