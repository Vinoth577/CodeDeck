# Backend parity audit — CodeDeck (Rust) vs skillrack-cli (Python)

Date: 2026-12-18. Read-only audit. No live SkillRack request was made; no
credential was read. Sources: `HANDOFF.md`, `DECISIONS.md`, `README.md`,
`docs/design/ui-ux-plan.md`, `docs/milestones/M0-AUDIT.md` …
`M9-VALIDATION.md`, `tools/RUST-CLI.md`, `docs/audits/migration-blueprint.md`,
all Rust crates under `crates/`, and the Python reference under
`~/Projects/skillrack-cli/skillrack/`.

Re-verified during this audit: `cargo test --workspace --offline` passes
(52 tests: captcha 4, core 13, http 9, parsers 4, runtime 22, crawl 0).

## Verdict (short)

**The work is not wasted and the two projects are not doing unrelated
things — but the actual live SkillRack backend is 0% implemented in Rust.**
What exists is the deliberate offline foundation (M0–M9): captcha decoder,
shared HTML/partial parsers, a generic HTTP/JSF transport, the bundled
offline corpus + search, local user-state, a jobs registry, credential
*storage* primitives, and an offline Product API/bridge skeleton. Every
live flow Python has — login, session restore, problem navigation, profile,
leaderboards, medals, stats, editor open, Save/Run/poll, catalogue crawl —
is still missing in Rust, by explicit milestone gating (DECISIONS C7, C12,
C15–C18; HANDOFF "next action"). No date or milestone number is assigned to
that work yet; it starts only on explicit approval.

## What Python (`skillrack-cli`) actually does today

Entry: `skillrack/cli/parser.py` → `auth_cmds`, `account_cmds`,
`leaderboard_cmds`, `medals_parser`, `problems_parser`, `stats_parser`,
`update_cmds`. Library facade: `skillrack/site.py` (`Skillrack`) +
`site_actions.py`. Transport core: `session/` (client/login/flow/forms/
account/profile), `httputil.py` (view-expire/session-expiry checks),
`datatable.py` (PrimeFaces paginator payload + partial post),
`problems/` (nav/paging/parsers/learn/crawl/solved), `solver/`
(entry/captcha/editor/payload/run), `leaderboards/`, `medals/`, `stats/`,
`credentials/` (keyring → private 0600 file), `watch/` (Playwright mirror —
intentionally dropped in CodeDeck, DECISIONS A1).

Per top-level command:

| Command | Python implementation (live behaviour) |
|---|---|
| `login` | `session/login.py`: GET `/faces/ui/login.xhtml` first (ALB stickiness + JSF session cookies), POST `/j_security_check` (`j_username`/`j_password`, `Referer`+`Origin`, **no** auto-redirect), reject-markers (`not valid`/`invalid login`/`login failed`) vs redirect handling, manual redirect follow. `session/flow.py:authenticate`: tries `www.skillrack.com` then apex `skillrack.com`; a *rejected* password never retries (lockout), an accepted-but-unauthenticated host falls through. On success: `identify()` parses `NAME-<roll>@<college>` from `/faces/ui/profile.xhtml`, cookies saved 0600 (`session/client.py`, 45s/15s timeouts, browser UA, redirects on). `cli/auth_cmds.py` then stores the password (keyring preferred, file fallback; stored under both `roll` and `roll@college`). |
| `logout` | `cli/auth_cmds.py:cmd_logout`: deletes password (keyring+file, both key variants), cookie file, remembered username, watch profile dir. |
| `whoami` | `cli/account_cmds.py` + `session/flow.py:ensure_session`: reuse saved cookies, else fresh login; prints name/roll/login-id + credential backend. |
| `status` | `cli/account_cmds.py:cmd_status`: config dir/file presence, cookies presence, username, backend name, password stored? (`credentials/store.py`: `SKILLRACK_CREDENTIAL_STORE=auto\|keyring\|file`, `SKILLRACK_PASSWORD` env read-only override). |
| `profile` | `session/profile.py:unlock_profile`: GET `/faces/candidate/manageprofile.xhtml`, find gate form by field `j_id_3i:j_id_3l`, submit **all** form fields incl. Proceed button (empty value) + ViewState, one attempt only (lockout risk). `profile_parse.py`: Id/ResumeId/Regn/LoginId/Valid Till, plans, college/degree/mentor, recovery email. `resume_parse.py` via `fetch_resume`: `/profile/<id>/<key>` → `/faces/resume.xhtml?id=&key=`, stats (rank/medal counts/solved) + certificates. |
| `leaderboards` | `leaderboards/board.py`: GET `leaderboardtest.xhtml?RT=codetest` / `leaderboardmcq.xhtml?RT=CUMULATIVESCORE`; paginator posts to table `statustbl` (`status_SUBMIT`, `table_value`, `encode_feature`); `parse.py` rows `name/branch/registration/score` ranked by `data-ri`; page or all-pages with dedupe (max 200). |
| `medals` | `medals/fetch.py` + `parse.py`: GET `/faces/ui/reputation.xhtml`; own/branch/team gold-silver-bronze cards; student table `rptbl` paging (rows must equal server page size) and first-name filter post (`rptbl_filtering`, filter field discovered by regex `rptbl:*:filter`). |
| `update` | `updater/` + `cli/update_cmds.py`: check/download/rollback of a **standalone binary install of the Python CLI itself**. Not a SkillRack-site feature; not backend parity. (CodeDeck equivalent would be Phase-6 app packaging.) |
| `problems` | See breakdown below. |
| `stats` | `stats/mcq.py` (`reportcenter.xhtml`, `exam_SUBMIT`, view button `exam:tbl:{row}:j_id_40`), `stats/code.py` (`codereportcenter.xhtml`, `j_id_3i_SUBMIT`, table `tbl`, 1 row/page, render `reportpanel tbl`), `stats/score.py` (`scoreanalysis.xhtml` GET-only — never clicks "Analyse Now"; `timeanalysis.xhtml` form `report:j_id_3p/3w/4a_input` + `j_id_4l`). Parsers: `score_parse.py`, `code_parse.py`, `mcq.py` parse functions. |

### `problems` breakdown (Python)

- Browsing: `problems/nav.py` drill-down `trackshome.xhtml` →
  `codeprogramgroup.xhtml?gt=CODETRACK&lev=N` (Level 1: `lev1.xhtml` /
  `gt=CODETUTOR`) → category → track → set → problem list. Button posts send
  **only** ViewState + the clicked button + `*_SUBMIT` markers (sending other
  buttons makes the last action win — verified live in Python).
- Parsers (`problems/parsers_lists.py`, `parsers_detail.py`, models in
  `problems/models.py`): JSF button regexes
  `pkglistform:cttbl:(\d+):j_id_41`, `pkglistform:j_id_49:(\d+):j_id_4h`,
  `cttbl:(\d+):j_id_4u`, `pctbl:(\d+):j_id_5w`; `ProgramID-(\d+)`,
  `Max Execution Time Limit`, `(Id-\d+)` title suffix, `Solved By N Users`;
  detail = ribbon set title + `j_id_6l` card paragraphs/pre blocks +
  base64 captcha PNG (`data:image/png;base64,...`, padding repaired).
- Paging: `problems/paging*.py` PrimeFaces datagrid
  (`<id>_pagination/_skipChildren/_first/_rows`, `pcform_SUBMIT`) driven by
  the paginator script config `rows:N,rowCount:M`; `find_problem` searches
  across pages by index or program-id.
- Level 1 Learn: `problems/learn.py` chapters
  (`j_id_4i:(cttbl\|completedtbl):N:j_id_(4q\|4z)`), `tutorprogram.xhtml` /
  `tutorprogramsummary.xhtml`, unit selector `j_id_3o`;
  `learn_harvest.py` harvests every completed unit via partial-Ajax change
  posts; `problems/solved.py` posts only selector+Show to
  `viewsolved.xhtml` (the page's pending-programme buttons are state-changing
  and are never sent).
- Crawl: `problems/crawl*.py` in-order walk levels→categories→tracks→sets,
  ProgramID dedupe, `--max-sets/--max-problems` caps, failures collected,
  `complete` flag, JSON catalogue out.
- Solver (`problems solve/solution/editor`, `solver/`): list→detail→captcha
  submit (`capval`/`proceedbtn`/`code_SUBMIT`)→editor. Editor has two shapes:
  free (`txtCode` textarea, Save/Run found **by label**, languages from
  `langs_input`, `onclick` `p:`/`u:` execute/render lifted per-button) and
  multifib (`#multifibpanel` `<pre>` + text inputs → `{0}..{n}` template).
  Free CODETRACK editors require a snapshot-poll post before Save/Run
  (tutor editors must **not** snapshot — it view-expires and poisons
  ViewState). Whole-form posting with `pf_list` (space-joined, **not**
  commas — commas silently no-op). Run = post + poll every 5s (default
  180s) via `find_poll_id`; custom-test toggle (`customtc` →
  `customtcpanel` input/output textareas). Captcha: Pillow bitmap decode
  (bottom 45% band, threshold 128, exact glyph templates) with manual
  fallback (raw PNG saved, prompt or `CaptchaRequired`). A successful real
  run marks the problem solved on the site; custom tests are the safe path.

## What Rust (CodeDeck) actually does today

Verified in code, not just docs. For each Python area: status =
**Done** (ported, tested), **Primitive** (generic building block exists,
no site flow uses it), **Stub**, **Missing**, or **Rust-only by design**.

| Python area | Rust today | Status |
|---|---|---|
| `htmlutil.py` DOM + `htmltext.py` | `crates/parsers/src/html.rs` (515 lines: tree, `card_of`, `text_of`, `raw_text`, `cells_of`, `header_text`, `description_of`, entity handling), `html_text.rs` (`html_to_text`). 53/53 golden parity (M2). | **Done** (shared helpers only — see below) |
| `partial.py` | `crates/parsers/src/partial.rs`: `partial_updates`, `viewstate_of_partial`, `progress_text`, `result_text`, `find_poll_id`, `is_terminal`, `is_success`. | **Done** |
| Captcha (`solver/captcha_bitmap.py`) | `crates/captcha/src/lib.rs`: identical glyph table, luma/threshold-128/bottom-45% crop, column-run segmentation, abstain-`None`. Pure Rust PNG (no Pillow). 125/125 golden parity (M1). Path-only at the API boundary (`solve_captcha_at_path`). | **Done** — strongest parity item |
| `session/forms.py` | `crates/http/src/form.rs` `JsfForm`: `parse_all`, `find_with_field`, `view_state`, `button_payload` (ViewState+`*_SUBMIT`+clicked), `ajax_payload`, `action_url`, `pf_list`. Note: Rust reads textarea text / selected `<option>`; Python `forms.py` reads only the `value` attribute — semantics differ and are **unverified against live pages**. | **Primitive** (generic, no cassette/live proof) |
| `datatable.py:page_payload` | `crates/http/src/form.rs:paginator_payload(PaginatorRequest)` — field-for-field same shape (pagination markers, events, table_value, encode_feature, form marker, ViewState). Python's `post_page` (POST→fragment+ViewState) has no Rust equivalent. | **Primitive** |
| `httputil.py` retry/checks | `crates/http/src/client.rs`: GET retries only (429/502/503/504, ×2, capped exp. backoff, numeric `Retry-After`), POST single-shot never retried, global 1 req/s burst-2 queue + GET coalescing (`queue.rs`, DECISIONS B8/C12 — a deliberate improvement over Python), in-memory or caller cookie jar, cancellation throughout. **Missing vs Python:** `check_response` equivalents (view-expire `/viewexpire.xhtml`, session-expired detection), browser UA, explicit timeouts (45s/15s), redirect policy control (login needs no-follow-then-manual-follow), www/apex host fallback, cookie save/load. | **Primitive** |
| `session/` login/flow/account/profile | Nothing. `grep` of `crates/` finds **zero** occurrences of `skillrack.com`, `j_security_check`, login paths, or site component IDs. No `Account`/`ProfileInfo` models, no login/identify/ensure-session functions. | **Missing** |
| `problems/` nav/parsers/paging/learn/crawl/solved | Nothing live. No level/category/track/set/problem models, no button-ID regexes, no navigation chain, no datagrid paging driver, no detail parser, no crawl. `crates/crawl/src/lib.rs` is a 3-line doc stub with an empty `Cargo.toml` (0 tests). Instead, Rust has the **offline corpus plane**: `crates/core/src/content.rs` loads the bundled `skillrack-solutions` snapshot (938 statements = 582 with `program_id` + 356 L1 Learn units, 1,238 solutions, commit `adaf6b6…`), frontmatter parsing, tiered search, statement/solution lookup. This answers "read a statement offline" but is a different data source from live site navigation (no button IDs, ViewStates, `solved_by`, captcha, or per-user live state). Search parity: 0/12 top-10 vs Python difflib baseline, 8/12 top-1 — documented reviewed deviations (M4), not parity. | **Missing** (live) / **Rust-only** (offline corpus) |
| `solver/` editor/captcha-gate/save/run/poll | Captcha decoder done (above). Editor parser, captcha submit, snapshot post, Save, custom toggle, Run+poll loop: none. `RunEvent`/`RunPhase` types exist (`crates/runtime/src/jobs.rs`) but **no code ever emits them** except dummy test jobs. | **Missing** (except captcha decoder) |
| `leaderboards/`, `medals/`, `stats/` | No URLs, component IDs, fetchers, parsers, or models anywhere in Rust. Only the generic paginator payload primitive exists. | **Missing** |
| `credentials/` + `config.py` | `crates/runtime/src/credentials.rs`: `CredentialStore` trait keyed by account+purpose (`Password` / opaque `SessionCookieJar`), `CredentialSecret` zeroized + redacted Debug, desktop `PrivateFileCredentialStore` (atomic, 0600, rejects broader perms). **Not** wired to anything: the HTTP jar is never serialized into it (M6 gap, stated in docs), no OS-keyring adapter, no `roll`/`roll@college` variants, no env override, different file schema/path than Python, mobile needs the Dart `flutter_secure_storage` host adapter (not built). | **Primitive** |
| `updater/` | No equivalent. Rust has `ContentStore::refresh` (`crates/runtime/src/content_store.rs`) — GitHub-commit-pinned manifest → SHA-256-verified tar.gz → atomic snapshot swap — but that refreshes the **corpus**, not the app, and M4 records that the upstream manifest does not exist yet, so it cannot succeed live as-is. | **Rust-only** (different purpose); app update = Phase 6, undecided |
| `watch/` (Playwright) | Intentionally not ported (DECISIONS A1). | Dropped by decision |
| CLI/interactive | `crates/runtime/src/bin/codedeck-smoke.rs`: flag-only local JSON smoke tool (`--search/--statement/--solutions/--bookmarks/--note/--streak/--captcha`); its own help states it does not access SkillRack or accept credentials (DECISIONS C18). No login/logout/whoami/status/profile/problems/stats/medals/leaderboards/update flags. | **Rust-only** (dev tool) |
| Product API / FFI | `ProductApi` (`crates/runtime/src/api.rs`): search, statement, solutions, attempts, bookmarks, notes, drafts, site-status get/set, settings, streaks, jobs list/status/cancel/subscribe, captcha-by-path. Bridge `ApiHandle` (`bridge.rs`, FRB 2.13.0, generated into `ffig/`, M9) exposes only: open, commit, search, statement, solutions, bookmarks, notes, captcha. **No** login/session/run/crawl/sync/analytics/leaderboard/medals/contests/profile operations — all promised in `docs/design/ui-ux-plan.md` §7, none implemented. `ui/` is still frozen and unwired (C3/C17). | **Primitive** (offline slice) |
| Jobs/events | `JobRegistry` (`jobs.rs`): in-process Tokio tasks, cancellation-token + 250ms abort grace, sequenced `JobEvent`s, typed Run/Crawl/Sync payloads defined. Generic machinery works (tested); no real run/crawl/sync job is ever spawned. Sync-event types exist but `ContentStore::refresh` is not wrapped as a job. | **Primitive** |

### Direct answer per your positional list

| Python command | Rust status |
|---|---|
| `login` | **Missing.** Only credential *storage* primitives exist; no login flow, no session restore, jar never persisted. |
| `logout` | **Missing** as an operation (`CredentialStore::delete` exists). |
| `whoami` | **Missing.** |
| `status` | **Missing** as an operation (no status report; no keyring/env parity). |
| `profile` (+ resume) | **Missing.** No gate unlock, no parsers/models. |
| `leaderboards` | **Missing.** Generic paginator payload only. |
| `medals` | **Missing.** Generic paginator payload only. |
| `update` | **N/A to backend** (Python binary self-update). Rust corpus-refresh is a different mechanism, currently unusable live (no upstream manifest). |
| `problems` (levels→…→show/crawl/solved/units) | **Missing** live. Offline corpus search/statement/solutions exist instead (different source). |
| `problems solve/solution/editor` | **Missing.** Captcha decoder ported; editor/run/poll/save/custom all missing. |
| `stats` (mcq/code/score/time) | **Missing.** |

## Why it is this way (docs, not drift)

The sequence was deliberate and recorded: backend-first milestones M0–M8
(DECISIONS Section C) scoped M3 to "HTTP + JSF execution core … Tests use
mock server/cassettes; **live probes only after approval. Real runs can mark
problems solved — never run live without explicit approval**" and C7/C12/C15/
C16/C17/C18 repeatedly defer login, run submission, crawling, and all account
operations to "operation-specific approval". M2/C11 explicitly excluded
"feature-specific problem/profile/stats/medal models". M6/C15: "defines
abstractions only: no live login, session refresh, site request, or
submission". HANDOFF's next action is app integration under C3 (UI approval)
and warns: "Do not perform live site access or real submissions without
operation-specific approval."

So Codex stopping at M9 is the docs working as written — but note the
sequencing cost: M7–M9 built the Product API/bridge around an offline-only
surface, so the bridge DTOs will need revision once live operations land
(including streaming events, which M9 explicitly left out).

Historical sizing (superseded blueprint, for scale only):
`docs/audits/migration-blueprint.md` Phase 3 "port the network/session core"
was estimated at 4–6 weeks. No current milestone, date, or estimate exists
in `HANDOFF.md`/`DECISIONS.md` for the live backend.

## Risks / discrepancies found

1. **Uncommitted work.** `git log` shows only the scaffold commits
   (`142fd18`, `32591a2`); all of M1–M9 is modified/untracked working-tree
   state. A checkpoint commit is advisable before building on it.
2. **"M0–M9 done" is true only under each milestone's scoped definition.**
   Read as "backend done" it is false — every milestone doc's "Known limits/
   Deferred" section says so.
3. **§7 contract vs reality.** `ui-ux-plan.md` §7 promises `run.execute`,
   `catalog.refresh`, `leaderboard.fetch`, `medals.list`, `contests.list`,
   `progress.analytics`, daily/sessions/notifications — none exist beyond
   event *types*. UI work against §7 will hit missing APIs.
4. **Form-semantics divergence** (Rust textarea/select handling vs Python
   `forms.py` attribute-only) and **missing HTTP controls** (redirect
   policy, timeouts, UA, view-expire/session checks, host fallback) mean the
   generic transport still needs cassette/live verification before any
   site flow is built on it.
5. **Corpus refresh cannot work live yet** (upstream snapshot manifest
   missing, M4); search ranking is a reviewed deviation, not parity
   (0/12 top-10).
6. **Desktop credentials are plaintext-file only** in Rust (0600-protected),
   with no keyring adapter — weaker than Python's keyring-first default.

## What "implement the actual backend" still requires (proposed order)

1. **Session/lifecycle** (the gate for everything): base-URL constants
   (www→apex), UA/timeouts/redirect policy, cookie-jar load/save through
   `CredentialStore` (`SessionCookieJar` purpose), `check_response`
   equivalents (view-expire, session-expired), login (GET bootstrap → POST
   no-follow → reject-marker detection → manual redirect follow; never
   retry a rejected password), `is_authenticated`/`identify`,
   `ensure_session`, plus `login/logout/whoami/status` Product API + bridge
   ops. Mock-transport tests first; read-only live smoke only after approval.
2. **Navigation port**: models + list/detail/learn/solved parsers (golden
   fixtures from Python tests, M2-style), `post_button` chain, datagrid
   paging driver — `problems levels/categories/tracks/sets/list/show/solved/
   units` read-only first.
3. **Datatable consumers**: `post_page` equivalent, then leaderboards,
   medals, stats (centralised per-area IDs/paths — Python keeps them
   per-module; Rust currently has none).
4. **Profile**: gate unlock (verify the `j_id_3i:j_id_3l` field live or
   discover it by placeholder) + profile/resume parsers.
5. **Solver**: editor parser (free+multifib, label-discovered buttons),
   captcha gate submit (decoder ready; PNG extract from detail parse;
   manual-answer path via host), snapshot rules (CODETRACK yes, tutor no),
   Save, custom toggle, Run+poll as a `JobKind::Run` job emitting
   `RunEvent`s, view-solution. Live gate: custom-input safe run first;
   a real (solving) run only with separate explicit approval (C7).
6. **Crawl job**: implement `codedeck-crawl` on top of (2), emitting
   `CrawlEvent`s, populating the `SiteStatus` overlay (B9), checkpointed/
   resumable per A3.
7. **Wiring**: extend `ProductApi` + bridge for all of the above including
   streamed events, mobile secure-storage host adapter, and only then a
   separately-gated live read-only smoke CLI (per C18). App self-update
   stays a Phase-6 packaging decision; do not port Python's `updater/`.

## Bottom line

Same destination, foundations genuinely ported and parity-tested where
claimed (captcha, shared parsers); the entire live plane — every command in
your list except the storage/transport primitives behind `login` — remains
to be built, in the order above, starting with session/login. Nothing built
so far needs to be thrown away, but nothing built so far can talk to
SkillRack yet either.
