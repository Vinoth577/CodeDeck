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

• Screen/component: ContinuePracticeCard
• Spec section(s): CONTINUE PRACTICE header, up to 3 divider-separated problem rows (number, title, difficulty badge, relative timestamp, Resume → action), first-run empty state, and compact mobile layout
• Goal: Build the dark-mode Continue Practice card that lists recent problem attempts with difficulty and timestamp metadata or displays an honest first-run empty state using passed-in values.

Reference:
/home/karthi/Projects/CodeDeck/rough_drafts_ui/continue_practice_desktop.jpg

/home/karthi/Projects/CodeDeck/rough_drafts_ui/continue_practice_mobile.jpg

GENERAL:
- implement along side home/stats/
- should be reusable, dont hardcode anything
- we will create the test script and call this with values
- then render and verify



ContinuePracticeCard:
• Header Row: Split row with uppercase CONTINUE PRACTICE on the left and a muted "View all →" link on the right, separated from the list below by a full-width 1px hairline divider (Border).
• List Rows: Up to 3 ledger rows separated by full-width 1px hairline dividers (Border), each containing:
	• Title Line: Monospace problem number (Muted text), middle dot separator, and bold problem title (Primary text).
	• Metadata Line: Difficulty pill badge (Easy: #132D24 fill / #34D399 text, Medium: #172554 fill / #60A5FA text, Hard: #2E1A0E fill / #F59E0B text) followed by relative timestamp ("14m ago" in Muted text).
	• Trailing Action: Right-aligned "Resume →" action label (Secondary text).
• First-Run Empty State: When no attempts exist yet, replace the rows with an honest empty-state message and a single action button to browse problems.

MOBILE:
• Icon-Only Trailing Action: Replaces the "Resume →" text label with a compact trailing arrow (→) on the right edge to give problem titles extra horizontal room.
• Single-Line Title Truncation: Ellipsizes long problem titles (042 · Merge Intervals) on a single line so row heights stay uniform.
• Tighter Row Padding: Reduces outer card padding and vertical row spacing (10px–12px) while keeping the difficulty badge and relative timestamp ("14m ago") aligned on the second line.


Ignore Rules (Reference Mockup):
	• Omit Leading Icons: Do not render the leading amber stopwatch or empty circle icons shown on the left of each row in the reference image.
	• Omit Language Text: Do not render the programming language name ("Rust") shown next to the difficulty pill in the reference image.
  Omit "View all" Link: Do not render the "View all →" link on the right side of the CONTINUE PRACTICE header row shown in the reference image.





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

