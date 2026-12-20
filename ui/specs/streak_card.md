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

• Screen/component: StreakCard
• Spec section(s): Streak header (STREAK, BEST), hero streak counter with flame icon, 7-day activity tile row (completed, active today, inactive states), first-run empty state.
• Goal: Build the dark-mode Streak card that displays active streak metrics, a 7-day activity strip, and an honest first-run empty state using passed-in values.


GENERAL:
- we can use this for both desktop and mobile
- /home/karthi/Projects/CodeDeck/rough_drafts_ui/streak_desktop_mobile.jpg reference image
- write along side home/stats/, something like home/streak/ 

STREAK:
• Header Row: Uppercase STREAK label on the left, paired with uppercase metadata ("BEST: 14D · 7-DAY ACTIVITY") on the right.
• Hero Metric Row: Left side shows an outlined flame icon (Streak), large bold streak count ("7"), and "day streak" label; right side shows an "Active today" status pill (#2E1A0E fill, Streak text).
• 7-Day Activity Strip: 7 evenly spaced columns (M T W T F S S), each with a centered day letter above a rounded square day tile (8px radius):
	• Completed past days: #132D24 fill, #1F4B3C border, centered checkmark icon (#34D399).
	• Today (active): #2E1A0E fill, 1.5px Streak border, centered flame icon (Streak).
• First-Run Empty State: Before the first attempt, replace the ember count and active status with an honest empty-state message while keeping the 7-day strip in its inactive state.


IGNORE:
Omit Status Pill: Do not render the "Active today" / inactive status pill badge on the right side of the streak metric row shown in the reference image.

RULES:
- dont hard code any values, 
- u have to create the test script and call this with passing values, 
- then we will render and verify the design. 
- u created code should be very reusablity. 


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


