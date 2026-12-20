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

- **Screen/component:** `CalendarAndChallengeCard`
- **Spec section(s):** `Monthly streak calendar grid with month navigation (< >), solved-day highlights, and Today's Challenge section (title, summary, difficulty/topic badges, solve button, bookmark/star actions)`
- **Goal:** `Build a unified dark-mode card split by a divider that pairs an interactive monthly coding streak calendar on top with the daily coding challenge prompt and actions on the bottom`

Drafted: 
/home/karthi/Projects/CodeDeck/rough_drafts_ui/CalendarAndChallengeCard_desktop.jpg

/home/karthi/Projects/CodeDeck/rough_drafts_ui/CalendarAndChallengeCard_mobile.jpg

GENERAL:
• Unified Container: Single vertical panel (Surface + 1px Border, 12px radius) housing both sections inside one card.
• Horizontal Split: Full-bleed 1px Border divider separating the top Calendar section from the bottom Today's Challenge section.
• Consistent Header Pattern: Both sections start with a horizontal row pairing an uppercase left label (Secondary text) with right-aligned controls or status metadata.

Calendar:
• Top Bar: Uppercase CALENDAR label on its own row, followed by a split row with the bold month/year (December 2026) on the left and < / > icon buttons on the right.
• Weekday Row: Equal-width 7-column header (S M T W T F S) centered above each date column in Muted text.
• Date Matrix: 5-row by 7-column grid with centered fixed-height (32px) cells; leading and trailing adjacent-month days render in Muted text, while inactive current-month days use Primary text.
• Connected Streak Bands: Adjacent active days in the same row merge into a continuous horizontal pill (#132D24 fill, #34D399 text) with rounded outer ends (8px) and flat inner seams (0px).
• Single Active & Today Cells: Isolated active days render as individual rounded squares (8px radius, #132D24 fill, #34D399 text); the current day renders as a circle (#193D30 fill, 1.5px #34D399 border, bold #FAFAFA text).
• Summary Footer: Left-aligned row below the grid pairing a 6px circular dot (Pass) with the active count label (`N active days this month` in Secondary text).

Challenge:
• Header Row: Split row with uppercase TODAY'S CHALLENGE on the left and a trailing clock icon + countdown timer ("14h 22m left") on the right.
• Title & Summary: Bold problem title (Primary text) followed by a concise 2-line description (Secondary text).
• Tag & Difficulty Row: Horizontal wrapping row of compact pill badges:
	• Easy: #132D24 fill, #34D399 text.
	• Medium: #172554 fill, #60A5FA text.
	• Hard: #451A03 fill, #FBBF24 text.
	• Topic tags: Neutral Raised surface fill with Secondary text.
• Action Bar: Horizontal row at the bottom with a primary CTA button ("Solve Challenge →", Primary action fill, Background text) on the left and two trailing square icon buttons (Bookmark and Star, Raised surface fill, Border outline, Secondary text) on the right.
• Empty/Disconnected State: When challenge data is unavailable, show a concise offline/unloaded status message with a muted retry button in place of the problem details.


MOBILE:
• Merged Calendar Header: Combines the CALENDAR label and abbreviated month navigation (Dec 2026 < >) onto a single top row, removing a full vertical line.
• Tighter Grid & Footer: Compresses calendar row heights slightly and shortens the footer label ("N active days").
• Condensed Challenge Copy: Shortens the countdown text ("00h 00m"), trims the summary to a single line, and shows the primary topic pill (Arrays) to prevent wrapping.
• Full-Width CTA: Stretches Solve Challenge → to fill the remaining horizontal width beside the Bookmark and Star icon buttons.

IGNORE:
Omit submission/success stats: Do not render submission counts or success rate text (ignore them if shown in reference images).

RULES:
- **No Hardcoded Values:** Never hardcode titles, numbers, dates, countdowns, difficulty labels, or topic tags inside UI widgets. Pass all data through constructor parameters or typed view models.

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
