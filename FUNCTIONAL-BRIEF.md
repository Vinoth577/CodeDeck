# CodeDeck — Functional brief for a redesign

> **Purpose:** hand this document to any designer/frontend AI to produce a new
> design from scratch. It contains **product and functional requirements only**;
> visual treatment is governed by the selected Zinc Mono Ledger direction in
> `DESIGN-CONCEPT.md` and its approved [Practice screen in Figma](https://www.figma.com/design/SPlD8AMcI2Kt2ht6av6ify?node-id=2-30).
> Layout details for screens not yet shown remain open within that system.
>
> **Sources:** `DECISIONS.md` (authoritative), the implemented product/API
> contracts previously recorded in the `docs/` corpus (removed 2026-12-18), and
> the implemented Rust API (`crates/runtime/src/api.rs`, `crates/runtime/src/bridge.rs`,
> `crates/core/src/{content,state}.rs`). Where docs disagreed, `DECISIONS.md` wins.
>
> **Platforms:** Windows, Linux, macOS, Android, iOS (one app, all five).
> **Model:** Flutter UI + Rust core over `flutter_rust_bridge` (bindings pinned 2.13.0).

---

## 1. What the product is

CodeDeck is a practice app for **SkillRack** learners (students/practitioners
doing focused coding practice on phone or desktop). The core loop:

> pick a problem → understand it → write code → run/submit it → see precise
> feedback → track progress → keep a daily streak alive

It is **not** a browser and contains **no embedded web view for solving**:

- Code executes by pushing it over plain HTTP into SkillRack's **real site
  editor** (the existing JSF/HTTP flow), then polling for results.
- There is **no watch/mirror feature, no Playwright, no browser automation on
  any platform** — decided, permanently out of scope.
- Problem statements and reference solutions come from an **offline local
  corpus**, so browsing/reading/searching/designating works with no network.

### The three functional planes

| Plane | What it does | Needs network? |
|---|---|---|
| Content | 938 problem statements + 1,238 reference solutions, searchable offline; refreshed in-app by downloading a snapshot (see §4) | Only to refresh |
| Execution | Sign-in, opening the site editor, running/submitting code, polling results — all HTTP against skillrack.com | Yes |
| Captcha | Deterministic bitmap decoder that reads the site's numeric captcha image locally; abstains (never guesses) when unsure | No |

---

## 2. Hard functional constraints (not design choices)

1. **No screen ever blocks on the network.** Long operations (sync, crawl, run)
   are in-app jobs: the user can navigate away and keep using the app; the job
   keeps running in the foreground and its result is there when they return.
   Jobs are **not** OS background execution — on mobile the OS may suspend the
   app and pause/resume them. Never promise otherwise. Jobs must be
   cancellable and resumable/restartable after suspension.
2. **A real (non-custom-test) run can mark the problem solved on the user's
   SkillRack account.** It is a mutating action: confirm before submitting;
   custom-test runs are the safe, non-mutating path.
3. **Credentials and session cookies never reach the UI layer.** They live in
   the Rust core's credential store (OS keychain/keystore on mobile, protected
   private storage on desktop) and must never appear in logs, events, errors,
   or screens. Errors crossing to the UI are typed, non-secret codes + messages.
4. **Never retry a rejected password** (account lockout risk). Silent
   re-authentication is allowed only when saved credentials are accepted.
5. **Status is always conveyed in words/text**, never by a graphical cue alone
   (solved / attempted / new / unknown must be readable without colour or icons).
6. **Two different "statuses" must never be conflated** (see §3): the trust
   level of a corpus reference solution vs. the user's own site state.
7. **Capability honesty:** don't render a control for something the backend
   cannot do unless it shows an honest disabled reason (see §9).
8. **Offline behaviour is per-feature and must be explained in the UI:**
   content search/reading, drafts, bookmarks, notes, attempts and streaks all
   work offline; sign-in, run/submit, leaderboards, medals, contests and
   corpus refresh do not. Disabled actions must say why.

---

## 3. Domain model (the data the design must accommodate)

### 3.1 Corpus item (problem) — 938 total, two kinds

- **582 "program" problems** — have a numeric `program_id` that keys the live
  site editor page. These can be opened in the editor and run/submitted.
- **356 Level-1 "Learn" units** — have a chapter title but **no `program_id`**:
  statement + solution only, plus an "Open Learn page" action. **No editor,
  no run** for these. The design must handle this variant distinctly.
- Identity: `program_id` when present, otherwise the statement's repository
  stem (slug). Both are stable deep-linkable ids.
- Fields per item: title, level (1–3), category, track, set, unit label,
  chapter title (Learn units), languages available, language used, contract,
  shape, solution count, tags (derived from contract/shape/language metadata),
  full statement (Markdown body), examples/IO formats/constraints inside it.

### 3.2 Reference solutions (per problem, per language)

Corpus holds 601 Python · 392 C · 117 Java · 100 C++ · 19 SQL · 9 fill-in-blanks
solutions. Each solution carries a **trust level**, ordered best→worst:
`verified-recorded` > `solved-inspected` > `site-viewed` > `unsolved-authored`.

- Authored (`unsolved-authored`) solutions are the lowest trust: present them
  collapsed/labelled unverified, **never auto-run them** as the user's code.
- After the user personally runs a solution/code and it passes, it may be
  upgraded locally to a "verified by you" state.
- A problem may have **no** reference solution — must have an empty state.

### 3.3 User's site status (separate from §3.2) — per problem

`solved` / `attempted` / `unknown` (default, un-synced). Unknown counts as
"not solved" in filters. This is the user's state on SkillRack, learned from a
post-login catalogue sync (job), back-filled to `unknown` where never synced.
It is **never** derived from corpus solution presence.

### 3.4 Local user state (all offline, keyed by corpus id)

- **Attempts:** verdict text, optional runtime, language, mode (run vs submit
  vs custom test), timestamp, and the user's local calendar date (drives
  streaks). Full per-problem history, newest first.
- **Bookmarks:** add/remove/list.
- **Notes:** free text per problem; empty note = deleted.
- **Drafts:** per-problem code + language + last-saved time; autosaved.
- **Streaks:** current streak (today counts if active, else yesterday, then
  consecutive active days backwards) and a calendar of active days over an
  arbitrary range. An "active day" = at least one recorded attempt that date.
- **Settings:** appearance (`system` | `light` | `dark`), optional default
  language, optional daily-reminder time (`HH:MM`, 24h local). (Text-size and
  code-font-size preferences appear in older wireframes but are **not** in the
  current backend settings model — designer may propose them as new backend work.)

### 3.5 Jobs (long operations)

Kinds: `run`, `crawl` (catalogue sync), `sync` (corpus refresh). Lifecycle:
`queued → running → completed | failed | cancelled`, with monotonically
sequenced progress events. Failure categories are non-secret codes:
authentication-required, network, invalid-data, storage, internal.
Run events stream: phase (preparing / loading editor / submitting / polling),
per-test-case result, stdout, stderr, final verdict. Crawl events: page
progress, per-problem status updates, finished count. Sync events: download
progress (bytes received/total), installed commit, unchanged commit.

---

## 4. Content plane behaviour

- **Bundled corpus** ships with the app (known-good snapshot, commit SHA known).
- **Refresh:** check the upstream commit; download only on change; verify the
  archive (SHA-256) and validate contents; atomically swap to the new snapshot,
  keeping the last-good copy; rebuild the search index. Any failure leaves the
  active snapshot untouched and surfaces a recoverable error. (Note: the
  upstream snapshot manifest does not exist yet, so live refresh cannot succeed
  today — see §9.)
- **Search semantics (fixed, already implemented):** fully local and instant.
  Ranking precedence: normalized exact title → title prefix → title-token match
  → statement substring → edit-distance fallback. Deterministic tie-break
  (numeric ids ascending before slug keys). Debounce input 200–300 ms.
- **Filters/facets:** level, category, user site status
  (`solved` | `attempted` | `not_solved` | `unknown`), tags. Sort control.
  Pagination (`page`, `page_size`, `total`). Returning from a detail screen
  restores scroll position and filters.
- Corpus staleness (age since last successful sync, source commit) must be
  visible somewhere, with a one-action refresh.

## 5. Execution plane behaviour

- **Sign-in:** login id + password form. Saved-credentials fast path (prefill /
  "continue as \<id\>"). Session restore from stored cookies with silent
  re-auth when possible; expired session → re-auth, not an error wall.
  Invalid credentials → error on the field, password cleared, no retry loop.
  Enter submits; validate on submit or when leaving a field only.
- **Open editor:** for `program_id` problems only, after sign-in. The editor is
  reached over HTTP (JSF form flow into the site's real editor); a captcha gate
  may intervene (see §6.3). Two editor shapes exist on the site and the UI must
  support both: (a) free-code editor with language choices; (b) fill-in-the-
  blanks editor with numbered inline slots and `blank[n/total]` progress.
- **Run:** two modes — *custom test* (user-supplied input/output; safe, does
  not affect site state) and *real run/submit* (executes against the site's
  test cases; **can mark the problem solved** → confirm first). Progress
  streams (queued → running phases → per-case results → verdict); cancellable;
  leaving the screen does not cancel it. Every completed attempt is recorded
  locally (verdict, runtime, language, mode, date) and feeds streaks/history.
- **Open on site:** resolves `program_id` → the live problem page URL (external).
  Learn units instead get "Open Learn page".

## 6. Screens — content, actions, states

Layout and visual treatment for screens not yet drawn remain the designer's
choice within the selected Zinc Mono Ledger system. The screens/flows below
(including deep links `/problem/:id`, `/leaderboard/:board`, `/run/:job`) are
the required information architecture and define the only screen destinations.
The Figma Practice frame is a visual reference; it does not add routes or
navigation destinations. Every screen needs **loading, empty (with an action),
error (with recovery/retry), and offline** states.

### 6.1 Sign-in / session status
Fields: login id, password. Actions: sign in, continue-with-saved-session,
retry (offline). States: default, saved-credentials, invalid-credentials,
network/offline, session-expired-then-restored, signing-in (fields locked,
progress shown inline — never a blocking spinner). Hidden until signed in:
the rest of the app shell.

### 6.2 Home / Today
Content: today's daily challenge (title, level, start action — *[GATED]*, §9);
streak count + last-7-days activity; one-line progress summary (today's
completed vs goal); continue/last-attempted problem (resume); aggregate stats
(solved / attempted / accuracy — accuracy needs live data); recommended
problems from weak categories (derived from attempts). States: brand-new user
(onboarding checklist: sign in → browse → bookmark → first run), no daily
challenge today, streak 0 (encouraging, no shame copy), offline (local
sections still render; live actions disabled with reason).

The user-approved Home composition and responsive shell are defined by
`DECISIONS.md` C22 and styled by `DESIGN-CONCEPT.md`. Keep the seven-day
calendar above Today's Challenge in the same clearly divided card. Selecting a
date opens that date's challenge when available. Until challenge data and
date-specific navigation are implemented, show an honest unavailable/empty
state; do not invent challenges or account data. The page has no “Home / Today”
title. In the first UI slice, Home and the app shell are in scope; other pages
are not.

### 6.3 Practice (browse/search)
The problem list. Local fuzzy search (offline-first), facet filters (§4),
sort, paginated results. Each row: title, user status (word, §3.3), level,
category, languages available, solution count. States: loading, no-matches
(clear-filters action), index-unavailable (retry), offline (fully functional;
live badges show `unknown`), stale index (age + sync action), syncing (list
stays interactive).

### 6.4 Problem detail
Content: rendered statement (theory, input/output formats, constraints,
examples); metadata (level, category/track/set, chapter for Learn units,
estimated time if known, `program_id`, your attempt count, site accuracy if
known); tabs/sections for **Statement · Examples · Solutions**; reference
solutions per language with copy action and trust label (§3.2); related/next
problems; your notes; your attempt history for this problem.
Actions: open editor (programs only), open on site / open Learn page,
bookmark/unbookmark, copy solution code, resume/edit draft.
States: loading, not-found (back action), offline (content works; editor/site
actions disabled with reason), no-reference-solution, Learn-unit variant (no
editor CTA).

### 6.5 Editor
Content: code editing surface for the chosen language; language selector;
per-problem draft (autosaved, restored silently with a "draft saved/restored
\<time\>" note, never a modal); console/output area; fill-in-blanks variant
(§5) when the problem is that shape. Actions: **run (custom test)**, **submit
(real run, with mutating-account confirmation)**, set language, wrap/font
toggles (designer option). States: no-session (read-only + sign-in action),
draft-restored, captcha-required (opens §6.6), running (streams into console;
buttons stay labelled, no blocking spinner), offline (editing/drafts allowed;
run/submit disabled with reason).

### 6.6 Captcha dialog (overlay, only when needed)
The decoder runs first, locally. This dialog opens **only** when it abstains
(`None` — it never guesses); on success there is at most a one-line
"captcha solved" note. Content: captcha image (passed to the UI by file path
only — image bytes never cross the Rust↔Dart boundary), numeric answer field
(focused on open, Enter submits, Esc closes). Actions: regenerate, skip (only
if the site allows skipping — hide it otherwise), continue. Invalid answer →
field error + fresh image. Never a browser popup.

### 6.7 Run progress + result
Progress: queued/running phases, per-test-case status with index/total,
elapsed time, current phase narration (e.g. "case 3/5"), streaming
stdout/stderr, cancel action, auto-scroll that releases when the user scrolls
(with a way back to live). Leaving keeps the job alive (§2.1); completion
notifies.
Result: verdict (accepted/passed vs failed), pass count vs total cases,
total runtime (and memory if reported), per-case table (status, time, memory),
stdout/stderr panes with copy, first failing case expanded with
input/expected/actual on failure. Actions: next problem, retry (same code),
view reference editorial (→ §6.4 solutions), return to editor.
States: queued, cancelling, failed (terminal error + retry/view-result),
partial results, result-unavailable (retry), offline.

### 6.8 Progress (user's own analytics — local)
Content: solved count (+ recent delta), streak calendar over a selectable
range, per-category mastery (from attempts), attempts-over-time series,
recent activity list (problem, verdict, language, time; tap → problem).
States: no activity yet (start-practising action), loading, error+retry,
offline (local data still works).

### 6.9 Leaderboards *[GATED]*
Boards: daily / weekly / all-time / track. Table: rank, user, branch, score.
The signed-in user's own row must be findable/pinned relative to their rank.
Pagination/load-more. States: loading, empty board, error+retry, offline.

### 6.10 Medals *[GATED]*
Earned vs locked medals; each shows name, and either earn date or the criteria
to earn it; counts of earned/locked; detail view on tap. States: loading,
empty, error+retry, offline.

### 6.11 Contests *[GATED]*
Contest list with status (upcoming / live / ended), countdown to start or end
(updating live), problem count, enter/remind actions, results for ended ones.
States: none scheduled, error+retry, offline.

### 6.12 Profile / settings
Content: account identity (name/roll/college when known), session status
(signed-in / not signed in / expires) with refresh-session action; corpus
source commit + last-sync time + sync-now action (with progress/failure-retry);
settings: appearance (system/light/dark), default language, daily-reminder
time + enable toggle (mobile; permission requested only when enabling);
about/version/licenses; **sign out** (deletes stored password + session
cookies; confirm first). States: signed-out, sync running/failed, offline
(sync disabled; settings still editable). Credentials themselves are never
displayed here.

### 6.13 Global overlays / ambient UI (required behaviours, no new destination)
- **Run status:** persistent, glanceable indication of active runs + streak +
  today's progress + sync state, visible from anywhere in the app. Use the Run
  progress/result screens for active work; there is no standalone job-list
  destination.
- **Completion/results notification:** non-blocking confirmation when a job
  finishes while the user is elsewhere, deep-linking to its result.
- **Offline notice:** persistent, non-modal explanation of what still works.
- **Desktop quick access:** keyboard-first navigation expectations — full
  keyboard operability, shortcuts for run/submit/bookmark/back, and a
  jump-to-problem/command search (the palette in current docs) on desktop.
  Touch targets must be usable and every action reachable by touch on mobile.
- **Local notifications (mobile):** at most two recurring — a daily-challenge
  reminder at the user's chosen time and an evening "streak at risk" nudge.
  Permission requested only on enable; tapping deep-links to Home/Today.

---

## 7. Global interaction rules

- Back navigation preserves list scroll + filters; deep links resolve to the
  same screens.
- Long operations never trap the user; near-instant ones show no spinner flash;
  long waits explain themselves and stay cancellable/leavable.
- Errors always carry context + a recovery action (retry, regenerate, sign in).
- Empty states always carry a next action.
- Loading placeholders should reserve space (no layout jump when content lands).
- Motion details remain an implementation choice within the quiet-motion
  direction in `DESIGN-CONCEPT.md`; reduced-motion preferences must be honoured.

## 8. Rate limiting & networking (invisible, but explains delays)

One global live-HTTP queue (1 request/second, burst 2), in-flight GET
de-duplication, retries with backoff **only** for idempotent GETs — form POSTs
are sent exactly once (they may mutate account state). This is why runs wait
briefly in "queued" state; the UI may say "waiting…" but never error spuriously.

## 9. Capability honesty — what exists today vs. what is gated

**Implemented in the Rust Product API now (offline slice, exposed over the
bridge):** corpus search/lookup/statement/solutions, bookmarks, notes,
drafts, attempts + history, site-status get/set, settings, streaks/calendar,
job list/status/cancel/subscribe, captcha decode-by-path, corpus source commit.
The bridge (`ffig/`) currently exposes: open, search, statement, solutions,
bookmarks, notes, captcha-path. Streaming job events and credential host
callbacks are contracted in Rust but not yet wired across the bridge.

| Area | Status |
|---|---|
| Practice search/browse, problem detail, solutions, bookmarks, notes, drafts, attempts, streaks, local progress, settings, captcha solver | **NOW** |
| Editor draft editing (local), Home (local parts), Progress charts | **PARTIAL** (local data only) |
| Sign-in/session, editor open, run/submit + polling, catalogue crawl, daily challenge, leaderboards, medals, contests, profile/resume/stats, corpus live refresh (upstream manifest missing), notifications scheduling | **GATED** — live SkillRack backend not yet implemented/approved; no live request has been made from Rust |

Design implication: gated screens must either be hidden, clearly marked
coming-with-reason, or built against the §5–§6 behaviour with an honest
disabled state — never as dead buttons. The designer should still design them
(they are the roadmap), but label them accordingly.

## 10. Out of scope (explicitly decided)

- Any browser/WebView/Playwright/watch-mirror behaviour, on any platform.
- OS-level background execution claims for sync/crawl/run on mobile.
- SQLite storage (state is JSON now, `redb` later — invisible to the design).
- App self-update mechanism (packaging decision deferred to a later phase;
  mobile updates come from the stores).
- The Python CLI as a user-facing companion (optional post-app phase only).

## 11. Reference implementation facts the designer may rely on

- Corpus snapshot currently bundled: commit `adaf6b6…`, 938 statements,
  1,238 solutions (languages in §3.2).
- Captcha decoder: deterministic, ~0.6 ms, 120/120 on the golden corpus,
  abstains on anything unreadable.
- Search golden behaviour is frozen (ranking in §4) — design may present
  ranking/ordering controls only over what the API returns (`Page`: items,
  page, page_size, total; facets in §4).
- Attempt verdicts are free-text strings from the site; runtime is optional.
- Settings model today: `appearance`, `default_language`, `daily_reminder_time`
  only (§3.4).

---

*End of brief. The selected visual system is defined in `DESIGN-CONCEPT.md`.
Layout and navigation details for screens beyond the approved Practice
reference remain open within that system.*
