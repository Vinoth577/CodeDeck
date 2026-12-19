# CodeDeck visual contract — Zinc Mono Ledger

This is the **only active visual design brief** for CodeDeck. The approved
reference is the dark desktop Practice screen in
[CodeDeck — Zinc Mono Ledger](https://www.figma.com/design/SPlD8AMcI2Kt2ht6av6ify?node-id=2-30).
Use that frame for Practice and extend its system consistently when other
screens are designed.

## Visual character

CodeDeck is a quiet, dense practice workspace. The content and navigation use
neutral zinc surfaces, thin borders, clear hierarchy, and restrained spacing.
JetBrains Mono gives titles, identifiers, metadata, counts, and controls an
instrument-like quality; Geist keeps explanatory text readable. Color signals
meaningful state only.

## Tokens

These values are the source for Flutter UI colors. Update both this table and
the code tokens together when the fresh UI is implemented and the approved
system changes.

| Token | Dark | Light | Use |
|---|---|---|---|
| Background | `#09090B` | `#FFFFFF` | Main canvas |
| Surface | `#101013` | `#FAFAFA` | Sidebar, footer, grouped panels |
| Raised surface | `#18181B` | `#FFFFFF` | Selected or hovered items |
| Inset surface | `#0D0D0F` | `#F4F4F5` | Search and input fields |
| Border | `#27272A` | `#E4E4E7` | Hairline separators and outlines |
| Strong border | `#3F3F46` | `#D4D4D8` | Focus and stronger boundaries |
| Grid line | `#101013` | `#FAFAFA` | Ledger canvas minor rules |
| Grid line strong | `#18181B` | `#F4F4F5` | Ledger canvas major rules |
| Primary text | `#FAFAFA` | `#09090B` | Headings and main content |
| Secondary text | `#A1A1AA` | `#52525B` | Supporting content |
| Muted text | `#71717A` | `#71717A` | Metadata and disabled states |
| Primary action | `#FAFAFA` | `#18181B` | Inverted monochrome action fill |
| Pass | `#22C55E` | `#16A34A` | Passed or solved state |
| Easy progress | `#245B49` | `#245B49` | Easy segment in the Home solved breakdown bar |
| Medium progress | `#294775` | `#294775` | Medium segment in the Home solved breakdown bar |
| Hard progress | `#7C4A21` | `#7C4A21` | Hard segment in the Home solved breakdown bar |
| Streak | `#FBBF24` | `#D97706` | Streak and attempted state |
| Failure | `#EF4444` | `#DC2626` | Failed or destructive state |
| Information | `#38BDF8` | `#0284C7` | Network or sync state |

Keep status understandable without color: use a word with its indicator. Do not
use accent colors for decoration or ordinary navigation. Dark surfaces rely on
borders for separation; do not add gradients, glow, glass, or decorative
shadows.

## Background

There is **one background for the whole app** and no per-screen backdrops:
`CodeDeckBackground` in `ui/lib/design/background.dart`.

- **Base canvas:** the Background token.
- **Ledger grid:** static one-device-pixel rules on a 32px module in Grid
  line; every fourth rule (128px) uses Grid line strong. Rules are square,
  anti-alias free, and do not scroll with content.
- No gradients, glow, glass, texture, or decorative shadows. The grid is the
  only mark on the canvas; content and navigation mount above it.

The grid steps are multiples of the 4px spacing base; light and dark map the
same two token roles.

## Type, spacing, and shape

- **Fonts:** Geist for body and explanatory text; JetBrains Mono for screen
  titles, problem titles, IDs, numbers, metadata, and compact controls. Bundle
  both with the fresh Flutter UI under `ui/`; do not download replacements.
- **Scale:** 4px spacing base; 8px controls, 12px grouped panels, and 16px
  dialogs/sheets. Keep text at 11px or larger.
- **Corners:** 8px controls, 12px panels, 16px dialogs/sheets; status chips may
  be pill-shaped.
- **Density:** compact rows with clear breathing room and a single-pixel
  divider. Keep contrast, focus visibility, keyboard access, and touch targets
  intact across layouts.

## Practice reference

The approved Practice frame establishes these elements:

- A persistent left workspace rail on desktop; touch-accessible navigation on
  narrow layouts.
- A slim top bar with section context, keyboard search access, and honest run
  and streak state.
- Search first, followed by compact level, status, language, tag, and sort
  controls.
- A visible offline/capability notice above a compact problem ledger. Each row
  groups title and metadata, with the problem ID and a readable status at the
  trailing edge.
- Pagination and a persistent activity/footer strip.

This frame is a visual reference only. Use the screen and route list in
`FUNCTIONAL-BRIEF.md` for product scope and navigation. Solutions live within
Problem detail; they are not a separate destination. Do not add destinations
that are absent from that brief.

Do not invent sample account data. Until account sync exists, show site status
as `unknown`; until jobs and streaks are connected, state that honestly. The
earlier Linux Practice screen was removed with the UI for a fresh start
(`DECISIONS.md` C21); when rebuilt, offline local-corpus search and the
unimplemented native bridge loaders on Windows, macOS, Android, and iOS must be
presented clearly.

## Home composition

The user's rough Home draft is the approved composition reference; apply this
visual system to it rather than copying its rough spacing or typography.
`DECISIONS.md` C22 owns the exact Home layout and responsive behavior. Keep the
calendar and Today's Challenge together in one card, calendar first and the
challenge below a clear divider. The streak area shows the seven-day activity
row; before the first attempt, use the empty-state message, then replace it
with the ember and active-day count once activity exists. Stats use three
aligned measures (solved, attempted, accuracy) and must use supported data
only. Continue Practice has a useful first-run empty state.

The Home header contains the app name and compact search. Do not add a “Home /
Today” heading. Use a foldable desktop navigation rail with profile controls
at its bottom; at narrow/mobile widths use icon-only bottom navigation. The
first UI slice implements the shell and Home only. These are layout rules;
the Zinc Mono Ledger tokens, typography, borders, and shared background above
remain the visual rules.

## Source of truth and implementation check

- Visual direction and tokens: this file and `DECISIONS.md` C19.
- Approved composition: the linked Figma Practice frame above.
- Implementation status: `ui/` has the design foundation and the first Home
  slice (responsive app shell, Home cards, and navigation shell). Challenge
  data and other pages are not implemented.
- Verify the rendered Practice screen against the Figma frame when Practice is
  implemented, and review Home against C22 and this system. Bridge integration
  alone does not mean the design is implemented. Record visual review as
  pending when a reliable rendered capture is unavailable.
