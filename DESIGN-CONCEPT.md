# CodeDeck — Design concept brief (DeepML-inspired, not a clone)

> **How to use:** give this file **together with `FUNCTIONAL-BRIEF.md`** to your
> design/frontend AI. `FUNCTIONAL-BRIEF.md` says *what* the app must do;
> this file says *how it should look and feel*. The user selected **Zinc Mono
> Ledger** on 2026-12-18; it is the single visual direction for implementation.
> The first Practice screen in Figma is the approved reference. The shadcn/ui
> comparison page is unselected and is not an implementation target.
>
> **Inspiration, honestly labelled:** the system below was reverse-engineered
> from the live Deep-ML site (`deep-ml.com`, scraped 2026-12-18 with a real
> browser — measured computed styles, both themes) and then adapted into an
> original direction for CodeDeck. Nothing here copies Deep-ML's layout, copy,
> artwork, or brand. Explicitly **not** targets: LeetCode, NeetCode — no
> dark split-pane editor clone, no purple gradients, no generic SaaS dashboard.

---

## 1. What Deep-ML actually does (measured, not guessed)

Deep-ML is a shadcn/zinc system with one rebellious typographic move. The
measured facts worth stealing *the discipline of*:

| Aspect | Measured value |
|---|---|
| Dark ground | `rgb(9,9,11)` — zinc-950 `#09090B` (HSL 240 10% 3.9%) |
| Card surface | same token as ground; separation comes from borders, not fill |
| Border | `rgb(39,39,42)` — zinc-800 `#27272A`, used on ~everything (most frequent colour on the page) |
| Text | `#FAFAFA` primary · `#A1A1AA` zinc-400 secondary · `#71717A` zinc-500 muted |
| Primary button | **inverted monochrome** — white fill `#F4F4F5`, near-black text, 6–8px radius. No brand colour on the main action. |
| Light theme | pure white ground `#FFFFFF`, primary flips to zinc-900 `#18181B`, borders `#E4E4E7`, muted fill `#F4F4F5` |
| Radius token | `--radius: 0.5rem` (8px); buttons 6–8px, cards ~12px, chips pill |
| Headings (marketing + problem titles) | **JetBrains Mono, 700**, tight leading (48px/1.0 hero, 30px problem titles) |
| App headings/body | Inter 400/500/600 on a base system-ui stack |
| Eyebrow labels | tiny uppercase mono, letter-spaced ("DAILY CHALLENGE · LAB") |
| Difficulty | a coloured dot + word — green `#22C55E` Easy, amber Medium, red Hard (`· Easy →`) |
| Accent colour use | almost none. Amber `#FCD34D` appears only for Premium/daily-flame. Colour = status only. |
| Texture | a subtle pixel/dot-matrix field behind the hero only; app screens are flat |
| Lists | grouped panels: rows separated by hairlines inside one bordered panel, arrow at row end |

The lesson is not the hex codes — it's the restraint: **monochrome structure,
one inverted primary action, colour only when it means something, mono type
doing the expressive work.**

---

## 2. Selected concept — "Zinc Mono Ledger"

**Approved visual reference:** [Practice · Desktop · Dark](https://www.figma.com/design/SPlD8AMcI2Kt2ht6av6ify?node-id=2-30)
in the CodeDeck Figma file. This first screen demonstrates the dark desktop
shell, search-first Practice layout, local/offline notice, readable status
labels, and persistent activity strip. Treat its layout as the starting
reference; the component rules below govern screens that are not yet drawn.

The second Figma page, `02 · Practice · shadcn/ui`, was made for comparison and
is explicitly unselected. Do not use it as a visual or component source.

The selected screen contains no image assets. Geist and JetBrains Mono are
already bundled in `ui/`; no additional fonts, icons, or images need to be
downloaded for this design.

**One-line idea:** a monochrome zinc instrument panel where every heading,
problem title, stat and label is set in JetBrains Mono, and all activity —
runs, attempts, streaks — reads like entries in a mark ledger.

**Why it fits CodeDeck specifically (not generic dev-tool):**

- SkillRack's world is *registers and marks*: roll numbers, `program_id`s,
  accuracy %, test-case verdicts, daily streaks. A ledger/bookkeeping
  metaphor is native to it; LeetCode's IDE-clone aesthetic is not.
- Mono headings make IDs, numbers and code feel like one material — the
  whole app reads as one instrument instead of "website + editor bolted on".
- Monochrome + inverted primary buttons make the *one* meaningful colour
  events (pass green, fail red, streak amber) land hard — exactly the
  feedback moments this app lives on.

**Signature element (the thing that must survive every redesign):**
the **Run Ledger** — run progress and results rendered as ledger lines
(`01 COMPILE · ok · 0.8s`, `02 CASE 3/5 · pass · 0.12s`, `03 CASE 4/5 ·
running…`) in mono, tabular-aligned, streaming live. Plus `program_id`
shown everywhere as a mono "reg. no." stamp (`#10167`). Nobody else's
practice app looks like a mark-ledger; that is the identity.

### 2.1 Colour tokens

Dark mode (default):

| Token | Value | Role |
|---|---|---|
| `bg` | `#09090B` | app ground |
| `surface` | `#101013` | cards/panels (barely lifted; border does the work) |
| `surface-raised` | `#18181B` | menus, popovers, hovered rows, selected chip |
| `surface-inset` | `#0D0D0F` | inputs, code/console wells |
| `border` | `#27272A` (or `rgba(255,255,255,.08)`) | hairlines everywhere |
| `border-strong` | `#3F3F46` | focus-adjacent emphasis, active tab |
| `text` | `#FAFAFA` | primary |
| `text-2` | `#A1A1AA` | secondary |
| `text-3` | `#71717A` | meta/disabled (never below body sizes) |
| `primary` | `#FAFAFA` bg + `#09090B` text | **the** main action (Run, Submit, Sign in) |
| `accent-pass` | `#22C55E` | pass / solved / valid only |
| `accent-streak` | `#FBBF24` | daily challenge, streak, attempted — CodeDeck's only "brand" colour |
| `accent-fail` | `#EF4444` | fail / destructive |
| `accent-info` | `#38BDF8` | network/sync state indicators only; ordinary links stay monochrome |

Light mode (full parity, not an afterthought):

| Token | Value |
|---|---|
| `bg` | `#FFFFFF` |
| `surface` | `#FAFAFA` |
| `surface-raised` | `#FFFFFF` (with the one permitted soft shadow) |
| `surface-inset` | `#F4F4F5` |
| `border` | `#E4E4E7` |
| `text / text-2 / text-3` | `#09090B / #52525B / #71717A` |
| `primary` | `#18181B` bg + `#FAFAFA` text |
| accents | same hues, one step darker for contrast (`#16A34A`, `#D97706`, `#DC2626`, `#0284C7`) |

Rules: no blue-tinted slate (that is the generic-dev-tool tell — zinc is
neutral); colour never decorates; status always dot/word + colour, never
colour alone; dark-mode semantic colours slightly desaturated.

### 2.2 Typography

Two families, both already bundled in this repo — zero new assets needed:

- **JetBrains Mono** — the expressive voice: screen titles, problem titles,
  hero numbers, streak count, every stat/ID/meta label, buttons' secondary
  text, the Run Ledger, code. Weights 500/600/700.
- **Geist** (body/UI sans; Deep-ML uses Inter — Geist fills the identical
  grotesque role and is already bundled) — statements, paragraphs, settings
  rows, descriptions. Weights 400/500/600.

Scale (base 14 desktop / 15–16 mobile, ratio ≈1.25):

| Role | Setting |
|---|---|
| Display (Home streak / Progress solved count) | JB Mono 700, 40–44px, lh 1.0, tabular-nums |
| Screen title (H1) | JB Mono 700, 28–30px, lh 1.1, tracking −0.01em |
| Section (H2) | Geist 600 18–20px **or** JB Mono 600 16px uppercase eyebrow-style — pick per screen, not both |
| Problem title in lists/detail | JB Mono 600/700, 15–17px |
| Body / statement prose | Geist 400, 14–15px, lh 1.55, measure ≤72ch |
| Meta / labels | JB Mono 500, 11–12px, uppercase, tracking +0.08em, `text-3` |
| Stats & numbers | JB Mono 500/600, tabular everywhere |

Hierarchy by weight+colour first, size second. Nothing below 11px.

### 2.3 Surfaces, radius, depth

- **Depth strategy: borders only in dark; hairline + one soft shadow in
  light.** No blur, no glass, no glow, no dramatic shadows anywhere.
- Radius scale: chips/pills full; buttons & inputs 8px; cards/panels 12px;
  dialogs/sheets 16px. Concentric rule (`outer = inner + padding`).
- Spacing: 4px base (4·8·12·16·24·32…); dense-but-breathing — 12–16px inside
  panels, 20–24px between groups, generous air around the one focal element
  per screen.
- Texture (use sparingly, it is Deep-ML's most distinctive surface trait):
  a faint dot-grid field — only on Home's daily-challenge panel, the
  empty states, and behind the streak heatmap. Never on editor or lists.

### 2.4 Components

- **Primary button:** inverted monochrome (above), 40px desktop / 48px
  touch, 8px radius, Geist 600 14px; press = scale .98 (100ms). One per
  screen region. Danger uses `accent-fail` outline, not fill.
- **Secondary/ghost:** transparent, 1px `border`, `text-2`→`text` on hover.
- **Tabs:** underline style — 2px `text` (dark) / `primary` underline on the
  active tab, muted inactive (Deep-ML's "All · Coding · Labs" pattern).
- **Chips:** pill, 1px border, mono 11px uppercase: difficulty = coloured
  dot + word; status = word (`SOLVED` green dot, `ATTEMPTED` amber,
  `NEW` hollow, `UNKNOWN` dashed-muted); selected filter chip fills
  `surface-raised`.
- **Grouped ledger panels:** related rows live inside **one** bordered
  12px panel, separated by hairlines, chevron/arrow at row end — never a
  floating card per item. (Practice list, solutions per language, attempts
  history, settings groups, job list.)
- **Inputs/search:** `surface-inset` fill, hairline border, mono placeholder
  counts/IDs where relevant; focus = `border-strong` + 2px ring in `text`
  colour (monochrome focus, not brand-coloured).
- **Progress:** 4px track (`surface-raised`), fill `accent-pass` for
  completion / `accent-streak` for today-goal; streak heatmap = 10px
  squares, 2px radius, amber intensity scale (empty = `surface-raised`).
- **Icons:** one line family only (Lucide/Phosphor-style, 1.5px stroke,
  rounded caps), 16/20px. No emoji. Logos/avatars: initials in a bordered
  square, mono.
- **Run console:** the Run Ledger (§2 signature) on `surface-inset`,
  mono 12–13px, per-case lines with right-aligned tabular times; stdout/
  stderr as collapsible mono blocks with copy.

### 2.5 Per-screen treatment

- **Home/Today:** focal = daily-challenge panel (amber left-edge accent +
  dot-grid texture + mono title + inverted primary "Start"). Beside/below:
  streak as a huge mono numeral + 7-day dot row; "continue" and stats as one
  grouped ledger panel. Weak categories as thin mono-labelled bars.
- **Practice:** search-first (inset mono-placeholder field). Facets as a
  chip row; results grouped by category inside ledger panels (Deep-ML's
  hub pattern) or one flat ledger panel — designer's choice, but rows are
  hairline-separated, title in mono, `program_id` + status word at the
  trailing edge. Pagination as mono `1–20 of 938`.
- **Problem detail:** title in mono bold; meta as a mono spec-strip
  (`ID 10167 · LEVEL 2 · C · ~40 MIN`); statement in Geist prose with
  IO-format blocks as inset mono wells; solutions = ledger panel per
  language with trust *word* chip and copy button; authored solutions
  collapsed under an "unverified — authored" divider.
- **Editor:** deliberately **not** LeetCode's left/right split clone.
  Desktop: statement/code on top, Run Ledger console as a bottom ledger
  strip (collapsible, ~35%); mobile: code full-screen, ledger as a
  draggable sheet, thumb-reach Run/Submit bar. Language selector as a mono
  chip; draft-saved note in mono meta. Fill-in-blanks slots rendered as
  underlined mono inputs inline.
- **Progress:** hero solved-count in display mono; streak heatmap in amber
  squares; category mastery as labelled thin bars; attempts-over-time as a
  single flat line (green, no fill gradient); recent activity as a ledger
  panel.
- **Leaderboards/Medals/Contests:** same ledger panels and mono numerals;
  your row inverted (`surface-raised` + primary left bar). Contests get the
  amber dot-grid treatment as the one decorative exception.
- **Login/Profile/Settings:** centred bordered panel on `bg`, mono title,
  labelled fields, inverted primary; settings as grouped ledger rows with
  segmented controls (System/Light/Dark as a mono segmented thumb — the
  Deep-ML sun/moon toggle pattern).

### 2.6 Motion & interaction feel

Quiet. 150–250ms ease-out (`cubic-bezier(.23,1,.32,1)`), press-down on
buttons, ledger lines streaming in during runs, job-dot pulse while a job
runs — nothing else moves. No scroll reveals, parallax, tilt, or animated
gradients. Honour reduced-motion (keep opacity, drop movement).

### 2.7 Explicit anti-clone rules

Do **not** copy from Deep-ML: pixel-art mascots/game banners, the
amber "Premium" pill, their hero layout/copy, the sign-in wall, or the
paid display font (Neue Machina) in their stack. Do **not** produce:
LeetCode-style green split editor, NeetCode purple, slate-blue generic
dev-tool palettes, gradient washes, glassmorphism, or identical floating
cards for every row.

---

## 3. Ready-to-paste combined prompt

> Design the CodeDeck app (Flutter, 5 platforms) from `FUNCTIONAL-BRIEF.md`
> using the selected **"Zinc Mono Ledger"** direction in this file. Start from
> the approved Figma Practice screen and extend the same system to Home,
> Problem detail, Editor + Run Ledger, and Progress in dark and light. Respect
> the capability
> honesty in FUNCTIONAL-BRIEF §9 (gate MVP-infeasible controls with honest
> reasons). Do not clone LeetCode/NeetCode or copy Deep-ML's artwork,
> layout, or copy. Monochrome zinc structure, inverted monochrome primary
> buttons, JetBrains Mono headings/stats, Geist body, colour only for
> status, borders-only depth in dark mode.

## 4. Non-negotiable quality gates

- Contrast ≥ 4.5:1 body text in **both** themes; visible focus rings;
  status never by colour alone (dot/word always).
- Touch targets ≥ 44px; full keyboard operability on desktop; dynamic
  text scaling must not clip.
- Every screen: loading (space-reserving), empty (with action), error
  (with recovery), offline states.
- Tabular numerals for all numbers/timers; reduced-motion respected.
- One icon family; no emoji icons; bundled fonts only where practical
  (this repo already bundles Geist + JetBrains Mono).

---

*Sources: live measurement of deep-ml.com (2026-12-18 —
homepage, /problems, /problems/1, dark + light); `ui-ux-pro-max` design-system
query "coding practice app dark minimal developer tool" (variant 4 / motion 2
/ density 8 — its slate palette was rejected in favour of measured zinc);
21st MCP reference patterns (Supabase/Evidence dashboards, activity-heatmap
components). Measured values above are facts about Deep-ML's current CSS;
everything CodeDeck-specific is original to this brief.*
