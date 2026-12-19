# CodeDeck — UI/UX Plan & Design Strategy

> **Status: archived historical snapshot.** This plan was recovered from the
> parent of commit `8660968b288cd2784253ea711c51b25fd4826dc4`. It is kept for
> reference only; `DECISIONS.md`, `FUNCTIONAL-BRIEF.md`, and `DESIGN-CONCEPT.md`
> are authoritative.
>
> Supersedes the GUI/UI sections of
> `../audits/migration-blueprint.md` and `../audits/red-team-*.md`; conflicts are resolved in
> `DECISIONS.md`.

**Premise (decided):** this is a **redesign**, not a 1:1 GUI port. The Rust backend
(scraping core) is the data source; everything above it — API contract, local data
model, information architecture, screens — is designed to serve the best possible
frontend. Backend changes are in scope to support the frontend.

**Existing assets (verified 2026-12-17):**

- `~/Projects/skillrack-captcha-solver/` — deterministic **bitmap captcha decoder**
  (120/120 accuracy, ~0.57 ms, no OCR/network/guessing). API: `solve_captcha_png()`,
  `decode_expression()`, `CaptchaChallenge` + image store for manual fallback.
  Rust port required for mobile (Pillow-free).
- `~/Projects/skillrack-solutions/` (github.com/k-karthikn/skillrack-solutions) —
  **938 problems**: `statements/` (Markdown + YAML frontmatter: `program_id` →
  live site page, level/category/track/set, contract, shape) + `solutions/`
  (601 py · 392 c · 117 java · 100 cpp · 19 sql · 9 blanks) + fuzzy query script.
  Kept fresh in-app via a **bundled corpus + HTTPS tarball refresh** (commit-SHA check, atomic swap; `DECISIONS.md` B1).
- **No Playwright · no browser · no `--watch` · on any platform.** Execution is
  pure HTTP against the site's real editor (the existing skillrack-cli flow).
  This removes the #1 mobile blocker from the migration risk list.

**Design intelligence used:** `ui-ux-pro-max` (design-system + Flutter stack + UX
domains), `interface-design` (craft discipline), `taste-skill` (house rules),
`frontend-design`, `web-design-guidelines`; component references via 21st MCP
(Baserow, Coder, Sourcegraph, VS Code, Amplitude, Evidence).

**Authoritative resolutions:** `DECISIONS.md` (A1–A5) wins on any disagreement
with older documents (`../audits/migration-blueprint.md`, `../audits/red-team-*.md`).

**Aesthetic:** Swiss Console — flat, crisp, zero blur/glass/shadow, hairline grid,
Geist + JetBrains Mono, green as the single action/success accent.

---

## 1. Product intent

- **Who:** a SkillRack learner — student or practitioner in focused practice
  sessions, on phone (commute/bed) or desktop (deep work). They just finished a
  problem or are about to start one. Not browsing — *practicing*.
- **Must accomplish:** pick a problem → understand it → write/submit code → see
  precise feedback → track progress → keep the streak alive.
- **Feel:** cold like a terminal, precise like an instrument panel. Dense, quiet,
  fast. The interface should disappear behind the work. Zero decoration that does
  not carry information.
- **Wonderful deltas vs. the site/CLI** (enabled by backend freedom):
  corpus-backed search (938 statements, instant + fuzzy, offline) with a
  reference-solution viewer per language, git-pull sync, faceted browse,
  bookmarks, notes, attempt history, streaks, spaced repetition, session goals,
  offline drafts, rich analytics, streaming run console, automatic captcha decode
  with a beautiful manual fallback, daily-challenge ritual, dark/light, keyboard
  shortcuts, command palette, local notifications.

### 1.1 Architecture — three planes

| Plane | Source | Update | Role |
|---|---|---|---|
| **Content** (offline-fast) | `skillrack-solutions` corpus → bundled copy + HTTPS tarball refresh | in-app non-blocking job (A3, B1) | statements, reference solutions, instant local search (fuzzy) |
| **Execution** (online) | skillrack.com via HTTP (JSF — existing solver flow) | live | push our code into the site's **real code editor**, Run → executes **on the site**, poll results → stream into Run Console |
| **Captcha** (offline) | bitmap decoder (Rust port) | embedded glyph table | auto-solve; manual dialog only on `None` (never guesses) |

- **Non-blocking rule:** every network / git / scrape operation is an **in-app
  non-blocking job** with visible status on the instrument rail. Jobs keep running
  while the app is in the foreground and the user navigates between screens; they
  are **not** OS-level background execution (iOS/Android may suspend the app and
  pause jobs — see `DECISIONS.md` A3). Screens are shells, not walls — the user can
  navigate away mid-sync or mid-run and come back to results.
- `program_id` in each statement's frontmatter is the stable key to the live
  problem/editor page — "Open on site" and run-against-site both resolve from it.

## 2. Direction: Swiss Console

**Signature (structural):** the **hairline grid** — panels are cells of a visible
1px grid, not floating rounded cards; plus a persistent **mono instrument rail**
(streak / today's progress / sync + job state) like an aircraft panel.

**Signature (interaction):** the **Run Console** — a terminal-grade pane that
streams compile → per-test-case → summary events live. The app's heartbeat.

**Domain exploration (SkillRack world):** problems, levels (Easy/Medium/Hard),
categories (Programming, Math, Logical Reasoning, Statistics, …), tracks/sets,
daily challenge, contests, run vs submit, test cases, accuracy %, medals,
leaderboards, streaks.

**Rejected defaults → alternatives:**

| Default | Alternative |
|---|---|
| Rounded floating cards + drop shadows | Hairline grid cells, zero shadow |
| Purple/indigo gradient accents | One green accent (`run/pass`) on cool neutrals |
| Inter/system sans everywhere | Geist (UI) + JetBrains Mono (data/code/labels) |
| Big friendly hero copy | Terse tracked mono eyebrows + precise statements |
| Emoji / mixed icon sets | One line-icon family (Phosphor regular or Material Symbols Outlined) |
| Glassmorphism, blur, glow | Zero blur, zero glow — borders and surface steps only |
| Mirroring site navigation (level→category→track→set→list) | Learner-first IA (§5) with faceted browsing |
| Blocking spinners while scraping | Non-blocking jobs + instrument rail; user keeps browsing |

## 3. Design tokens

### 3.1 Color (dark default; light supported)

| Token | Dark | Light | Role |
|---|---|---|---|
| `bg` | `#0B0F17` | `#F7F8FA` | App background |
| `surface` | `#11161F` | `#FFFFFF` | Panels, rows |
| `surface-2` | `#161C27` | `#F1F3F6` | Inputs (inset), hover, active nav |
| `border` | `rgba(255,255,255,0.08)` | `rgba(15,23,42,0.10)` | Hairline default |
| `border-strong` | `rgba(255,255,255,0.14)` | `rgba(15,23,42,0.18)` | Emphasis, dividers |
| `text` | `#E8ECF4` | `#0F172A` | Primary |
| `text-2` | `#9BA6B8` | `#475569` | Secondary |
| `text-3` | `#626D80` | `#94A3B8` | Muted / meta |
| `accent` | `#22C55E` | `#15803D` | Run, pass, primary action |
| `on-accent` | `#06130A` | `#FFFFFF` | Text on accent fill |
| `warn` | `#F59E0B` | `#B45309` | Attempted / caution |
| `danger` | `#EF4444` | `#DC2626` | Fail, destructive |
| `info` | `#38BDF8` | `#0284C7` | Links, neutral notices |
| `scrim` | `rgba(0,0,0,0.6)` | same | Dialog/modal backdrop |

Rules: color **communicates** (status, action, identity) — never decorates. One
hue per surface; only lightness shifts. Status never conveyed by color alone
(glyph + text always). Semantic colors desaturated slightly in dark mode.

### 3.2 Typography

- **UI:** Geist (400/500/600). **Data/code/labels:** JetBrains Mono (400/500/600).
  Bundled as Flutter assets (both OFL). Alternate pairing validated by design
  intelligence: JetBrains Mono + IBM Plex Sans.
- **Scale (ratio 1.25):** `11` mono eyebrow (uppercase, +0.08em tracking) ·
  `12` caption/meta · `14` body (desktop) / `15–16` body (mobile) · `16` h4 ·
  `18` h3 · `22` h2 · `28` h1 · `40` display/stat hero.
- **Hierarchy levers:** weight + color first (value 600/primary · label 500/secondary
  · meta 400/muted), size last. Never size-only hierarchy.
- **Rules:** `line-height 1.5` body, `1.2` headings; all figures
  `font-variant-numeric: tabular-nums` (Flutter: `FontFeature.tabularFigures()`);
  nothing below 11px; headings slightly negative tracking; prose measure ~72ch.

### 3.3 Spacing, radius, depth

- **Base unit 4px**; scale `4 · 8 · 12 · 16 · 24 · 32 · 48 · 64`.
- **Density: dense** (dashboard). Component padding `12×16`; panel padding
  `16–24`; section gap `24–32`; page gutter `16` mobile / `24–32` desktop.
- **Radius scale:** architecture (panels, rows, grids) `0` — the grid is sharp;
  controls (buttons, inputs, chips) `4`; dialogs/sheets `6–8` (mobile sheet top
  `12`). Concentric rule: `outer = inner + padding`.
- **Depth strategy — borders only (locked):** zero shadows, zero blur, zero
  glass. Elevation = hairline border intensity + surface lightness step +
  scrim. Dark mode lives on `rgba(255,255,255,0.06–0.14)` borders.

### 3.4 Icons

One family only: **Phosphor (regular/line)** or **Material Symbols Outlined**,
weights uniform, sizes `16/20/24`. No emoji, no mixed sets, no filled+outline
mixing. Status glyphs: `●` solved (accent) · `◐` attempted (warn) · `○` new (muted).

## 4. Components (measurements)

| Component | Spec |
|---|---|
| Button | h `36` desktop / `44` mobile · pad `12×16` · r`4` · 14/500 · 1px border. Primary: accent fill. Secondary: transparent + hairline. Ghost: no border. Danger: red. Press: `scale(0.98)` 100ms |
| Input | h `36/44` · bg `surface-2` (inset) · hairline · focus: accent border + 2px accent ring · **label above**, helper/error below 12px |
| Data row | h `40–44` · hairline separator · hover `surface-2` · status glyph + title (primary) + meta (muted mono) |
| Badge/chip | 11–12px mono uppercase tracked · hairline · semantic tint bg (accent/warn/danger at 10%) |
| Tabs | underline active (2px accent) for sections; segmented control for view toggles |
| Panel | hairline border, r`0`, `surface` bg, header = mono eyebrow + optional action |
| Dialog/Sheet | r`6/8` · scrim backdrop · hairline · focus trapped, Esc closes |
| Toast | bottom (mobile) / bottom-right (desktop) · hairline · mono 12px · auto-dismiss 4s, errors persist |
| Skeleton | fixed-height hairline blocks (no shimmer flash) — reserve layout space |
| Empty state | mono eyebrow + one line + one action button |
| Status rail | h`28` · 11px mono muted · `STRK 12 · TODAY 3/5 · SYNC ● · JOBS 2` · accent only on live states; tapping a running job opens its detail |
| Job badge | rail chip for non-blocking work (corpus sync, crawl, run) — pulsing dot only while active, never blocks navigation |

## 5. Information architecture & navigation

**Not** the site's level→category→track→set→list. Learner-first:

```
Home/Today     daily challenge (focal), streak instrument, continue, quick stats
Practice       faceted browse: search + level/category/status chips → problem list
Progress       streak calendar, category mastery, attempts over time, activity
Compete        leaderboards, medals, contests
Profile        account, settings, appearance, sync, about
```

- **Desktop:** left rail `240px` (hairline right border); active item:
  `surface-2` + 2px accent left bar + primary text. Content max-width fluid;
  problem detail uses a 2-pane layout (statement | actions/meta).
- **Mobile:** bottom nav, **≤5 items**, targets ≥44px; active = accent icon+label.
- **Back behavior:** predictable, preserves list scroll position & filters;
  deep links via `go_router` (`/problem/:id`, `/leaderboard/:board`, …).
- **Command palette (desktop):** `Ctrl+K` — jump to problem, search, actions.
  Shortcuts: `Ctrl+Enter` run · `Ctrl+Shift+Enter` submit · `Ctrl+B` bookmark ·
  `Esc` back/close.
- **Non-blocking jobs never trap the user:** leaving a screen keeps the job running;
  the rail shows it; results land where the user expects (toast + screen state).

## 6. Screen specifications

Each screen: **focal** (one thing dominates) · layout · states.

1. **Login/Status** — focal: credentials card. Monogram in hairline square,
   form (visible labels), session status line, error states (bad creds /
   network / expired → silent re-auth). Saved-credentials fast path.
2. **Home/Today** — focal: **daily challenge panel** (title, level, CTA) with
   streak instrument beside it (count + 7-day dots). Below: continue card
   (last attempted problem), quick-stats strip (solved / attempted / accuracy —
   three hairline cells, mono tabular), recommended weak-category picks.
   Empty (new user): onboarding checklist.
3. **Practice browser** — focal: the list. Search runs on the **local corpus
   index first** (instant, fuzzy, works offline — mirrors `query_problems.py`
   semantics); a background refresh merges live site state (solved/accuracy).
   Facet chips (level, category, status: new/attempted/solved, tags) + sort.
   Dense rows with status glyphs. Skeleton loading · empty ("no matches — clear
   filters") · error (retry). Corpus-sync staleness shown as `INDEX 2d old`
   on the rail, with a one-tap corpus sync refresh.
4. **Problem detail** — focal: **the statement** (rendered from corpus MD —
   offline; prose ~72ch; IO formats & examples in hairline mono boxes;
   constraints). Tabs: Statement · Examples · **Solutions** (reference solutions
   per available language straight from the corpus, mono code panes with copy).
   Meta strip: level badge, category, your attempts, site accuracy, est. time,
   `program_id`. Sticky actions: Open Editor (primary) · Bookmark · **Open on
   site** (resolves `program_id` → live page) · history. Related/next.
5. **Editor** — focal: the code. Desktop split: editor `~60%` | console `~40%`
   (or bottom console `35%`). Toolbar: language chip, wrap/font toggles;
   actions: Run (secondary) · Submit (primary). **Run/Submit pushes the code
   into the site's real editor over HTTP** (existing solver/editor flow) and
   executes there — no browser, no Playwright. Mobile: editor full + console
   as draggable bottom sheet + thumb-reach action bar. Fill-in-blanks variant:
   numbered slots inline, `blank[3/7]` progress in mono. `re_editor` themed to
   tokens (line numbers muted, gutter hairline). Drafts autosave locally.
6. **Captcha dialog** — backend auto-decodes first (bitmap decoder, Rust port);
   manual dialog only on `None`: image (passed by **path only** across FFI),
   numeric input focused on open, Enter submits, Regenerate + Skip-if-allowed.
   Never a browser popup.
7. **Run progress** — signature moment. Streaming console driven by the poll
   loop: phase lines (`COMPILE → CASE 1/5 → …`), per-case status dots, tabular
   timings, auto-scroll (releases on user scroll), cancel. User may leave the
   screen; job continues; rail badge + toast on completion.
8. **Run result** — pass/fail matrix (per-case rows), runtime/memory, stdout/
   stderr panes with copy, verdict banner (accent/danger), CTA: Next problem /
   Retry / View editorial (corpus solutions).
9. **Progress** — hero stat (solved count, 40px tabular) + delta; streak
   calendar heatmap (hairline cells, accent intensity); category mastery bars
   (thin, hairline track); attempts-over-time line (1.5px accent, hairline
   grid, flat — no gradient fill); recent activity rows.
10. **Leaderboards** — board chips (Daily/Weekly/All-Time/Track); dense table:
    rank (mono) · user · score; **your row pinned** (surface-2 + accent bar);
    skeleton + empty + error states; pagination/infinite scroll.
11. **Medals** — hairline tile grid; earned: glyph + name + date; locked:
    muted + criteria hint; tap → detail sheet. Rarity chip.
12. **Profile/Settings** — account card (initials in hairline square), session/
    sync status, **corpus source + last sync + update button**,
    appearance (Dark/Light/System), text size, code font size, daily-reminder
    toggle (mobile), about/version, Sign out (danger ghost).
13. **Contests** (read-only, redesigned presentation) — cards with mono
    countdown timers, status chips (UPCOMING/LIVE/ENDED), problems list.

**Universal states (every screen):** loading (skeleton, not spinner) · empty
(with action) · error (with recovery: retry + context) · offline banner.
**Universal rule:** no screen ever blocks on network/git — jobs run behind the
rail, screens stay interactive (in-app non-blocking; no OS background-execution
claim).

## 7. Backend contract for the ideal frontend

The FFI contract shifts from "mirror `site.Skillrack`" to a **Product API**.
Scraping core keeps golden-parity tests; the product layer is new code with its
own tests.

```text
# Content plane — local corpus (instant, offline; non-blocking sync)
corpus.sync() -> stream SyncEvent              # tarball refresh + index rebuild job
corpus.search(query, facets{level,category,status,tags}, page) -> Page<ProblemSummary>  # fuzzy, local
corpus.statement(id) -> StatementDoc           # MD + frontmatter (program_id, level, shape…)
corpus.solutions(id) -> [Solution{lang, code, status}]

# Catalog (live site state merged over the corpus)
catalog.refresh() -> stream CrawlEvent         # in-app job
attempts.record(id, verdict, runtimeMs, lang, mode) -> ()
attempts.history(id) -> [Attempt]
bookmarks.add/remove/list()  notes.get/set(id, text)

# Ritual
daily.today() -> DailyChallenge?  streak.current() / streak.calendar(range)
sessions.start(goal) / sessions.summary()

# Run — executes ON THE SITE via HTTP editor bridge (no browser)
run.execute(token, code?) -> stream RunEvent{Phase, CaseResult, Stdout, Stderr, Done}
open_site(problem_id) -> url                  # program_id → live page
captcha.autoSolve(path) -> Solved | NeedManual(path)

# Jobs — non-blocking UX
jobs.list() / jobs.status(id) / jobs.events() -> stream JobEvent   # rail badges

# Analytics & social
progress.analytics() -> {byCategory, overTime, accuracy, timeToSolve}
leaderboard.fetch(board, page)  medals.list()  contests.list()

# Platform
sync.status()/run()  notifications.scheduleDailyReminder(time)  settings.*
```

### 7.1 Workspace layout (canonical)

```
code-deck/
  crates/
    core/            # domain models + error types (no I/O)
    http/            # reqwest (rustls-tls) + cookie_store, JSF form engine, paginator Ajax payloads, retry/backoff on tokio timers
    parsers/         # golden-tested ports of htmlutil DOM, partial.py XML, htmltext.py, regex extractors
    captcha/         # PNG decode + exact Pillow-parity luma + threshold + glyph template match
    crawl/           # catalogue crawler emitting events
    runtime/         # tokio runtime glue, cancellation token, PathProvider trait
  ui/                # Flutter app (Dart): lib/screens, lib/widgets
  ffig/              # generated flutter_rust_bridge bindings (build_runner)
  tests/golden/      # fixture corpus: captcha PNGs, problem HTML, partial-response XML, expected parse outputs
  tools/             # parity harness (Python vs Rust golden runner)
```

- **Local store:** attempt history, bookmarks, notes, drafts, streaks,
  settings, corpus copy + search index. Storage stays pure-Rust per red-team
  gate: JSON now → `redb` (embedded, pure Rust) when the corpus index outgrows
  JSON. **SQLite is not used** (`DECISIONS.md` A4); revisit only on an explicit
  new decision.
- **Corpus sync:** bundled known-good corpus + HTTPS tarball refresh of
  `skillrack-solutions` (`DECISIONS.md` B1): compare commit SHA, download only
  on change, verify, atomic swap, keep last good copy; index rebuild after
  swap; failures surface on the rail.
- **Offline:** statements, solutions, and search work fully offline; live site
  state (run/submit, accuracy, leaderboards) requires network — clearly marked
  `OFFLINE` on the rail, actions that need network disabled with reason.
- **Notifications:** `flutter_local_notifications` — daily-challenge reminder +
  "streak at risk" nudge (mobile-first).
- **Spaced repetition:** interval ladder resurfacing failed/attempted problems
  (lightweight SM-2 variant) — a frontend-driven feature the site never had.

## 8. Interaction & motion

- **Motion budget: subtle.** Only: press `scale(0.98)` 100ms · state transitions
  `150ms ease-out` (`cubic-bezier(0.23,1,0.32,1)`) · streaming console cursor ·
  job-dot pulse while active · skeleton (static, no shimmer flash). No page
  transitions >120ms fade.
- **Never:** parallax, scroll reveals, tilt, glow pulses, animated gradients.
  Actions repeated 100×/day get **no** animation.
- **Reduced motion:** keep opacity/color, drop movement.
- **Feedback:** every async op shows stable progress (streaming where possible);
  near-instant ops (<200ms) show nothing (no flash); long waits explain
  themselves (`RUNNING 12s · case 3/5`) and stay interruptible/leavable.

## 9. Accessibility (hard gates)

- Text contrast ≥ 4.5:1 (both themes); large/UI ≥ 3:1.
- Focus rings visible (accent, 2px) — never removed; sensible tab order.
- Touch targets ≥ 44×44; ≥ 8px between targets; no hover-only affordances.
- Visible labels on all inputs; errors under their own field; validate on blur/
  submit (never on first keystroke or focus).
- Status = glyph + text, never color alone; headings one level at a time;
  dynamic text scaling must not break layouts.
- Keyboard: full nav + shortcuts on desktop; bottom nav ≤ 5 on mobile.

## 10. Reference patterns (21st MCP)

| Reference | Take | Reject |
|---|---|---|
| Baserow dashboards | KPI strip cells → quick-stats / stat hero | card shadows |
| Coder governance table | dense data rows, mono meta columns | glow |
| Sourcegraph | mono eyebrow labels + hairline rules as section headers | particle effects |
| VS Code | editor chrome: tabs, gutter, status bar, split panes | its palette |
| Amplitude grid | hairline cell grids (settings, medals) | — |
| Evidence | filter bar + table composition for Practice | — |
| GitKraken / Zilliz dark marketing | — (glow/blur off-brand) | everything decorative |

## 11. Delivery checklist (pre-ship)

- [ ] Every interactive: default/hover/active/focus/disabled · every data view:
      loading/empty/error/offline
- [ ] **No screen blocks on network/git** — jobs visible on rail, navigation free
- [ ] Contrast ≥ 4.5:1 in **both** themes; focus rings visible; tab order sane
- [ ] Touch ≥ 44px, spacing ≥ 8px; dynamic type doesn't clip
- [ ] **Zero** shadows/blur/glass anywhere (Swiss Console lock)
- [ ] All figures tabular-nums; status = glyph + text
- [ ] Reduced-motion respected; skeletons reserve space (no layout jump)
- [ ] Empty states carry an action; errors carry recovery
- [ ] Bottom nav ≤ 5; back preserves list state; deep links resolve
- [ ] Desktop shortcuts + `Ctrl+K` palette work
- [ ] Run console streams live and auto-scrolls (releases on user scroll)
- [ ] Corpus search instant + fuzzy; corpus sync visible and recoverable
- [ ] Captcha auto-solves; manual dialog only on decoder `None`
- [ ] **Zero** references to Playwright/browser/watch in any build target

## 12. Phasing impact

**Backend-first execution:** the user approved milestones **M0–M8**, which refine
the phases below inside the authoritative Phase 0–6 numbering (mapping and
scope clarifications in `DECISIONS.md` Section C). Parser golden fixtures are
part of scraping-core parity. UI (`ui/`) is frozen during M0–M8.

- **Phase 0** unchanged: fixtures/cassettes remain the scraping-parity corpus —
  they now cover the **execution plane** (HTTP editor/run/poll) only.
- **Phase 1:** split now also defines the **Product API** (§7) beside the site
  facade — the GUI contract is this document, not `site.Skillrack`.
  **`watch/` (Playwright) is deleted from scope entirely** — no desktop-only
  feature, no mobile gating needed for it.
- **Phase 2–3:** Rust core = execution plane (HTTP/JSF, golden parity gate) +
  captcha Rust port (small, required for mobile) + product layer (corpus
  index, attempts, streaks, analytics — own tests).
- **Phase 4:** FFI exposes Product API + `RunEvent`/`CrawlEvent`/`SyncEvent`/
  `JobEvent` streams + captcha-by-path.
- **Phase 5:** GUI built to **this spec** — fidelity target is `ui-ux-plan.md`,
  not skillrack.com. Content plane ships with corpus bundled + HTTPS tarball refresh.
- **Phase 6:** packaging unchanged (store updates mobile, signed updater desktop).
- **Phase 7 (optional, post-app):** decommission or retain the Python CLI as a
  headless companion (`DECISIONS.md` A2) — no exit gate until app parity.

---

*Sources: ../audits/migration-blueprint.md, ../audits/red-team-review.md; verified assets:
skillrack-captcha-solver (bitmap decoder, 120/120), skillrack-solutions
(938 problems, github.com/k-karthikn/skillrack-solutions, program_id frontmatter);
design intelligence from ui-ux-pro-max (`--design-system` dials variance 2 /
motion 2 / density 8 → "Minimalism & Swiss Style, App Shell" — confirms
direction), Flutter stack guidance (GoRouter, FutureBuilder), UX domains
(progress/empty/error/form rules); interface-design craft discipline; 21st
component references.*
