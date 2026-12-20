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

- **Screen/component:** `AppShell`
- **Goal:** `Re-Implementations of app shell(we can say upgrade)`

HEADER:
- Full-width header bar pinned to the top edge above `CodeDeckBackground`.
- no shadows or gradients, and all child items vertically centered.
- Left group (`20px` gap between elements):
  - App Logo `C` in bold JetBrains Mono (`17px`, `Primary text` token) or use svg logo.
  - Search input (`240px` width, `34px` height, `8px` corner radius) using `Inset surface` fill and `1px` `Border` outline, containing a leading search icon (`Muted text` token) and `"Search (Ctrl + K)"` placeholder in Geist (`12px`, `Muted text` token).
- Right group (`18px` gap between elements):
  - Streak counter: outlined flame icon (`Streak` token) paired with bold JetBrains Mono count (`14px`, `Primary text` token), e.g. `"12"`.
  - Sync status: circular refresh-arrows icon (`Muted text` token) paired with uppercase JetBrains Mono relative timestamp (`11px`, `Muted text` token), e.g. `"SYNCED 4m"`.
  Connectivity status pill: fully rounded pill (`Raised surface` fill, `1px` `Border` outline) with an icon + uppercase JetBrains Mono label (`11px`):
  - Online state: standard cloud icon + `"ONLINE"` label (`Pass` token / `#22C55E`).
  - Offline state: slashed-cloud (`cloud-off`) icon + `"OFFLINE"` label (`Failure` token / `#EF4444`).
- Exclude section labels, navigation items, run indicators, progress bars, notifications, and profile avatars from the header bar.

LEFT NAV SIDE BAR:
- Persistent full-height left navigation sidebar (`Surface` fill, `1px` right hairline border using `Border` token) with two width states: collapsed (`64px`) and expanded (`240px`).
- Top sidebar header (`64px` height, aligned with the top app bar, `1px` bottom `Border` separator):
  - **Collapsed — resting:** displays only the centered `28px × 28px` CodeDeck  logo mark.
  - **Collapsed — hover:** swaps the  logo mark for a `36px × 36px` `Raised surface` (`8px` radius) button containing a `panel-left-open` icon (`Secondary text` token), accompanied by a floating tooltip reading `"Open sidebar"`.
  - **Expanded — resting:** displays the `"CodeDeck"/svg text` bold JetBrains Mono wordmark (`17px`, `Primary text` token) on the left and the `panel-left-close` toggle button (`Secondary text` token) on the right.
  - **Expanded — toggle hover:** highlights the toggle button in a `36px × 36px` `Raised surface` (`8px` radius) container, swaps its icon to `panel-left-close` with a left-pointing chevron (`|<`), and shows a floating tooltip reading `"Close sidebar"`.
- Primary navigation list (stacked vertically below the header with `4px` gap and `12px` horizontal padding), containing four destinations in uppercase JetBrains Mono (`12px`):
  - `HOME` (house icon)
  - `PRACTICE` (code/terminal icon)
  - `PROGRESS` (bar-chart/activity icon)
  - `COMPETE` (trophy/swords icon)
  - **Nav item states:**
    - Resting: `Muted text` icon and label on transparent background.
    - Hover: `Primary text` icon and label over subtle `Raised surface` fill (`8px` radius).
    - Active / Selected: `Primary text` icon and label over `Raised surface` fill with a `1px` `Border` outline (`8px` radius).
    - Collapsed behavior: renders icon-only (`40px × 40px` centered square button) with a right-side floating tooltip showing the destination name on hover.
- Bottom footer section pinned to the base of the sidebar (`1px` top `Border` separator):
  - `PROFILE` entry (user-circle icon + uppercase `"PROFILE"` label when expanded; centered user-circle icon only when collapsed) sharing the same resting, hover, and active states as the primary nav items.

FOOTER:
- No footer, remove if already there. 

BACKGROUND:
- Solid flat background, uniform #09090B canvas, no grid, no lines, no pattern, no texture, no gradient, no glow, no vignette, no noise. Completely plain dark surface; the header bar is the only element.

RESOURCES:
reference images: 
    - ![alt text](../../rough_drafts_ui/appshell_header.png)
    - ![alt text](../../rough_drafts_ui/appshell_navbar_closed.png)
    - ![alt text](../../rough_drafts_ui/appshell_navbar_opened.png)
assets:
    app_logo_svg: ![alt text](../../rough_drafts_ui/codedeck_logo.svg)
    app_title_svg: ![alt text](../../rough_drafts_ui/the-word--codedeck--as-clean-wordmark-text-only--s.svg)

IMPORTANT RULES:
- dont hard code the values 
- every values and datas come from real source.
- so for testing , call them with passing those values and render the output to verify.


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