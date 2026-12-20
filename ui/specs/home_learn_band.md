# Screen spec: Home · Learn band

> Extends the Home content slice. The generated reference images are visual
> references only; this spec and `DESIGN-CONCEPT.md` win where they disagree
> (e.g. icon placement, the invented lime color stop, 10px tag text).

## Meta

- **Status:** draft
- **Owner:** CodeDeck project owner
- **Related decisions:** C19 (Zinc Mono Ledger), C22 (Home layout), C25 (shell).
  A new decision is needed before Learn becomes a navigation destination.
- **Functional scope:** `FUNCTIONAL-BRIEF.md` §6.2 Home. Learn track entry
  points are an extension; the brief does not list them yet, so this slice
  renders the band and calls a callback without adding routes.
- **Visual system:** `DESIGN-CONCEPT.md` (Zinc Mono Ledger; do not restate tokens).
- **References:** `rough_drafts_ui/home_learn_cards.png`,
  `rough_drafts_ui/home_learn_desktop.png`,
  `rough_drafts_ui/home_learn_mobile.png` (AI-generated).
- **Target platforms:** desktop + phone.

## Goal

Give the empty lower half of Home a quiet, useful Learn band: seven uniform
track cards (five languages, two data-structure tracks) that show solved
progress at a glance and one action each.

## Out of scope

- Track lesson/course screens, new routes, and navigation wiring.
- Live account data, sync, and solving counts (caller-provided only).
- A "Browse all" action, a plan/goals card, or any second band.
- Per-language colors, brand-colored logos, difficulty badges, carousels.
- Changing any existing Home card.

## Layout

### Desktop

- Regions (top -> bottom): existing Home dashboard (unchanged), then the Learn
  band spanning the full content width (same left/right edges, same
  `SingleChildScrollView`, 28px page padding, max width 1440).
- Band header: `LEARN` label, 28px below the dashboard, 12px above the grid.
- Grid: `auto-fill, minmax(260px, 1fr)`, 16px gaps, 4 columns at wide desktop.
  It folds automatically: 4 columns >= ~1088px content width, 3 >= ~808px,
  2 >= ~528px, else 1.
- Cards in a row share equal width and stretch to the tallest card in the row.
- No horizontal carousel at any width.

### Mobile / narrow (< 600px)

- Single column of dense track rows, 12px gaps, full width.
- Section label `LEARN` above, same 12px rhythm.
- No marks, no watermarks, no card padding beyond 12px.
- Order is fixed: Python, C, C++, Java, SQL, Data Structures · C,
  Data Structures · Java.

## Components (top -> bottom)

### 1. Learn header

- **Purpose:** name the band without competing with the page.
- **Content (exact):** `LEARN`.
- **Layout:** left-aligned, 11px JetBrains Mono, uppercase, letter-spacing
  1.2, muted text.
- **Do not:** add a trailing action, subtitle, count, or divider.

### 2. Track card (desktop / tablet)

- **Purpose:** one track of problems with progress and one action.
- **Content (exact):** mark tile, tag chip, title, meta, progress bar, action.
  - Titles: `Python`, `C`, `C++`, `Java`, `SQL`, `Data Structures · C`,
    `Data Structures · Java`.
  - Tags: `LANGUAGE` for the five languages, `DSA` for both data-structure
    tracks.
  - Meta: `<solved>/<total> solved` (e.g. `23/85 solved`); unknown counts
    show `--/-- solved`.
  - Actions: `Start learning` (0 solved), `Continue learning` (partial),
    `Review` (100%). Disabled reasons: `Catalog syncing`, `Catalog unavailable`.
- **Layout:** padding 20px, 12px radius, min-height 192px.
  - Row 1: 40x40 mark tile left, tag chip trailing.
  - Title: 12px below row 1, 15px mono semibold, max 2 lines.
  - Meta: 4px below title, 12px mono; numerals secondary, `solved` muted.
  - Bar: 8px below meta, full width, 6px tall, pill radius.
  - Button: 16px below the bar, full width, 34px tall, 8px radius, outline
    style (1px strong border, primary text, transparent fill; hover raised
    fill). Label 11px mono.
- **Data shown:** counts -> caller (`TrackProgress`); never invented.
- **Actions:** the button is the only interactive element; the card itself is
  not a button. Hover raises the card surface and border.
- **States:** see State matrix.
- **Notes / do not:** never color the tag; never show a percentage; never let
  the watermark sit above text or the bar.

### 3. Track row (phone)

- **Purpose:** the same information at minimum height.
- **Content:** title, tag chip, action, progress bar, meta.
- **Layout:** ~72px row, 12px padding, 12px radius, single column.
  - Line 1: title (13px mono, single line, ellipsize) + tag chip left;
    action button trailing (28px tall visual, >= 44px hit area).
  - Line 2: 4px bar (flex) + `--/-- solved` trailing (11px mono), 12px gap.
  - Short action labels on phone: `Start`, `Continue`, `Review`; disabled
    `Syncing`, `Unavailable` (the reason stays readable).
- **Notes / do not:** no mark tile, no watermark, no description.

### 4. Track mark tile and background watermark

- **Purpose:** identify the track without brand colors; make the card feel
  crafted without decoration noise.
- **Assets (monochrome SVGs, bundled with `flutter_svg`):**
  `ui/assets/tracks/python.svg`, `c.svg`, `cpp.svg`, `java.svg`, `sql.svg`
  (database glyph), `data_structures.svg` (tree/nodes glyph, shared by both
  DSA cards).
- **Mark tile:** 40x40, inset fill, 1px border, 8px radius, 20px mark centered,
  mark tinted secondary text. Monochrome only.
- **Watermark:** the same mark at 130px, anchored bottom-right, clipped by the
  card radius, behind all content, `IgnorePointer`, flat 5% opacity (8% on
  card hover). No blur, no glow, no color gradient. Hide on phone.
- **Do not:** use letter monograms, multicolored logos, or per-track hues.

## State matrix

| Component | Empty / first-run | Loading | Populated | Partial / unknown | Error | Disabled |
|---|---|---|---|---|---|---|
| Track card | `0/N` + `Start learning` | No spinner: local counts render at once; live refresh keeps last known counts | `x/y` + `Continue learning` | `--/-- solved`, bar omitted, button disabled `Catalog syncing` | `--/-- solved`, bar omitted, button disabled `Catalog unavailable` | Button visible but inert; reason is text on the button |
| Progress bar | Track only, no fill | Unchanged | Fill = solved/total | Hidden | Hidden | Hidden |
| Action button | `Start learning` | Normal | `Continue learning` or `Review` at 100% | `Catalog syncing` | `Catalog unavailable` | No-op on tap |

Rules: no fake counts; status is readable as text; a disabled control says why.

## Interactions

| Trigger | Precondition | Expected result | Out of scope / no-op |
|---|---|---|---|
| Click / tap action | counts known | Calls the caller's `onOpen(track)` callback | Route/screen is TBD until the brief lists Learn entry points |
| Hover card | pointer | Surface raised, strong border, watermark 8% | No lift/shadow |
| Focus button | keyboard | 1px primary focus border on the button | Card itself is not focusable |
| Enter / Space | button focused | Same as click | - |
| Tap disabled action | counts unknown | No-op; the reason label is visible | No tooltip-only explanation |
| Resize | any | Grid folds 4 -> 3 -> 2 -> 1; rows below 600px | No carousel |

One tab stop per card. Focus order follows card order.

## Content & data rules

- Copy (exact): `LEARN`, `LANGUAGE`, `DSA`, `Start learning`,
  `Continue learning`, `Review`, `Catalog syncing`, `Catalog unavailable`,
  `--/-- solved`.
- Counts format: `<solved>/<total> solved`. No percentage text anywhere.
- Progress fill color interpolates continuously between the two existing
  status tokens, yellow `#FBBF24` (low) and green `#22C55E` (full), by
  solved/total. Do not add a mid stop or any new color (the reference's
  `#84CC16` is not a CodeDeck token).
- 0 solved: no fill. Full: green.
- Tags and watermarks stay neutral; color only signals progress.
- Data that must NOT be invented: solved counts, totals, streak or account
  state, difficulty levels, challenge content.

## Responsive / accessibility

- Breakpoints: content < 600px -> rows; otherwise the auto-fill grid.
- Keyboard: one tab stop per card (its action); visible focus ring.
- Contrast: muted text on panel surfaces meets AA at 11px+.
- All text >= 11px (the tag is 11px, not the reference's 10px).
- Touch: phone action hit area >= 44x44 even though the visual button is 28px.
- Motion: watermark opacity transition 120ms ease-out; disable it under
  reduced motion.

## Implementation structure (reuse & cleanliness)

Folder: `ui/lib/home/learn/`, mirroring the existing `home/<concern>/` pattern.

| File | Responsibility |
|---|---|
| `learn_track.dart` | Immutable models: `LearnTrack` (id, title, kind, mark asset) and `TrackProgress` (solved, nullable total = unknown). |
| `learn_catalog.dart` | The seven track definitions as data; the band receives progress from its caller. |
| `learn_band.dart` | Section label + responsive switch (grid vs rows). No card internals. |
| `learn_track_card.dart` | Desktop/tablet card composition. |
| `learn_track_row.dart` | Phone row composition. |
| `learn_mark.dart` | Mark tile and background watermark (asset lookup, tint, opacity, clip, `IgnorePointer`). |
| `learn_progress_bar.dart` | Shared bar + yellow-to-green interpolation, used by card and row. |

Rules:

- Reuse `CodeDeckPanel` from `design/panel.dart` for the card surface; do not
  rebuild border/radius.
- Every color, radius and spacing value comes from `design/tokens.dart`; no
  literals in widgets.
- Card and row compose the same mark and bar widgets instead of duplicating
  visuals; each file owns one concern and stays under the 250-line ceiling.
- Widgets are data-in / callback-out: no navigation, network, or globals;
  `onOpen(LearnTrack)` is passed down.
- Tests live in `ui/test/learn/` (widget tests per component) and the preview
  harness renders desktop + phone captures.

## Acceptance checks (must pass)

- [ ] Learn band renders below the existing dashboard; no existing Home card changes.
- [ ] Header is only the `LEARN` label (no Browse all, no subtitle).
- [ ] Seven uniform cards in one auto-fill grid; DSA cards are not styled differently.
- [ ] Card anatomy as specified: mark tile top-left, tag top-right, title, meta, 6px bar, full-width 34px button.
- [ ] Watermark uses the same mark, bottom-right, 5% (8% hover), clipped, `IgnorePointer`, monochrome.
- [ ] No percentage text anywhere.
- [ ] Progress fill interpolates `#FBBF24` -> `#22C55E` only; no fill at 0; no new color tokens.
- [ ] Button labels follow progress; unknown counts disable with a visible reason.
- [ ] `--/-- solved` shown for unknown counts; no invented data.
- [ ] Phone (< 600px) collapses to dense two-line rows with no marks or watermarks.
- [ ] All text >= 11px; one tab stop per card; phone hit targets >= 44px.
- [ ] No new colors, fonts, gradients, glows, glass or decorative shadows.
- [ ] No new route or screen; the action only invokes a callback.
- [ ] Reuses `CodeDeckPanel` and design tokens; no hardcoded colors or radii.
- [ ] Card and row share the mark and progress-bar widgets (no duplicated visuals).
- [ ] No file in `home/learn/` exceeds the 250-line ceiling; models, layout and visuals are separate files.
- [ ] No fake/sample account data; unknown values stay `--/--` or explicit placeholder.
- [ ] Matches the visual system in `DESIGN-CONCEPT.md`.

## Verification evidence

- [ ] `flutter analyze`
- [ ] `flutter test`
- [ ] Preview render reviewed:
      `PREVIEW_DIR=/tmp/codedeck-preview flutter test tool/render_preview_test.dart`
- [ ] Screenshot/preview compared to references (attach paths):
- [ ] Notes / known gaps: counts and navigation are caller-provided; the
      Learn entry points need a `FUNCTIONAL-BRIEF.md` update before wiring.
