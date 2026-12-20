# HANDOFF — CodeDeck current state

Read `AGENTS.md` first. This file contains current state only; `DECISIONS.md`
owns decisions.

Updated: 2026-12-20.

## Current state

- M0–M9, the local Rust validation CLI, and the Linux bridge startup are
  complete.
- New `codedeck-site` crate (C23) adds the live Rust SkillRack backend and a
  non-interactive, flag-only JSON CLI (`codedeck-skillrack`) covering
  auth/session, profile, problem browsing/crawl/solved/units, solver
  editor/save/run/solution, stats, leaderboards, and Team Medals.
- Offline parser/editor/CLI tests were ported from the reference fixtures
  (`crates/site/tests/offline_parsers.rs`, `offline_editors.rs`,
  `cli_args.rs`).
- `profile` now defaults to `show`; `--help`/`-h` anywhere prints the
  top-level usage JSON.
- The Flutter UI was removed for a fresh start per `DECISIONS.md` C21: `ui/`
  (implementation, platform scaffolds, fonts/assets, tests, bridge smoke tool)
  and the UI navigation-scope sensor are deleted.
- `ffig/` remains the generated `flutter_rust_bridge` 2.13.0 package;
  `tools/ci.sh ffig` runs `dart pub get` and `dart analyze` on it.
- Rust backend crates, `assets/corpus/bundle.json`, golden fixtures, the local
  validation CLI, and bridge generation remain intact.
- The fresh `ui/` foundation includes Zinc Mono Ledger tokens, theme, bundled
  Geist + JetBrains Mono fonts, bundled logo/wordmark SVGs, and the single
  app-wide background (`lib/design/background.dart`: flat `#09090B` canvas with
  no grid or texture, per `DECISIONS.md` C25).
- Phase 1 of the post-audit refactor (see `DECISIONS.md` C24) is done with
  zero behavior change: no-op `progress` calls removed from the crawl
  flow, the dead `rows.last()` block in the stats code-report loop replaced
  by an equivalent `rows.is_empty()` check, `let _ = Options::parse(...)`
  no-ops replaced with direct calls, the duplicate `--page` parse in the
  medals handler removed, and the test-only parser re-exports gated
  behind a new `testing` feature of `codedeck-site` (self dev-dependency
  enables it for `crates/site/tests`).
- The first Home UI slice is implemented: responsive AppShell (shared 64px top
  row, 64/240px sidebar, PROFILE entry), compact mobile header, Home
  stats/continue panels, combined weekly calendar + challenge card, and
  icon-only mobile navigation. No footer; challenge data and live account
  status are not connected; placeholders communicate that state.
- Fresh UI work follows `FUNCTIONAL-BRIEF.md` (screens/routes),
  `DESIGN-CONCEPT.md` (Zinc Mono Ledger + Background, C19), and Section C scope
  (C20/C21).
- Native bridge loaders and packaging for Windows, macOS, Android, and iOS
  remain future work as before.
- Windows UI scaffold generated (`ui/windows/`, Flutter 3.50.3, binary name
  `codedeck`) so a Windows clone runs the UI with `flutter pub get` +
  `flutter run -d windows` and no `flutter create` step; run steps are in
  `ui/README.md`. The Windows build itself is unverified on this Linux host
  (needs a Windows machine or CI runner); Linux `flutter analyze`/`test`
  still pass after generation.
- Pending untracked UI files are committed individually (2026-12-20):
  `ui/specs/app_shell.md`, `ui/specs/cal-challenge-card-layout.md`,
  `ui/specs/continue_practice_card.md`, `ui/specs/stats-card-layout.md`,
  `ui/specs/streak_card.md`, and `ui/tool/render_account_home_test.dart`.
  `.vscode/` and `rough_drafts_ui/` are gitignored.

## Verification and remaining review

- Phase 1 checks (2026-12-19): `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, and
  `cargo test --workspace` all pass; `cargo build -p codedeck-site`
  (without and with `--features testing`) has no warnings.
- Live read-only smoke after Phase 1: `status`, `problems levels`, and
  `stats code` (exercises the modified code-report pagination loop) all
  returned JSON with `ok: true`.
- `tools/ci.sh python` passed on 2026-12-19: 9 tests; audit registered 190
  fixtures (captcha 125, parsers 53, search 12); parity comparisons 0.
- `tools/ci.sh rust` passed: fmt, clippy `-D warnings`, and workspace tests.
- `tools/ci.sh ffig` passed: `dart pub get` and `dart analyze`, no issues.
- `tools/ci.sh ffig-freshness` skipped: `flutter_rust_bridge_codegen` and
  `cargo-expand` are not installed on this host.
- `tools/ci.sh ui` passed on 2026-12-19: pub get, format check, analyze clean,
  12 tests. `flutter build linux --debug` succeeded; the live Linux app was
  captured at 1440x900 dark and matched the rendered background.
- After Home implementation: Dart format completed, `flutter analyze` passed,
  and `flutter build linux --debug` succeeded. Flutter tests were not run in
  this step; the updated screen still needs widget-test and visual review.
- Stats component slice (2026-12-19): added an importable `StatsCard` under
  `ui/lib/home/stats/`, with desktop/mobile layouts and nullable metric inputs;
  it is intentionally not wired into Home. The populated preview uses
  test-only values and the requested difficulty colors are documented tokens.
  `flutter analyze` and `flutter test` pass. Standalone Stats previews render at
  `/tmp/opencode/codedeck-preview/stats_desktop.png` and
  `/tmp/opencode/codedeck-preview/stats_mobile.png`. The full preview harness
  still fails on the existing mobile `ContinuePracticeCard` 16px overflow;
  the Stats captures pass individually.
- Standalone calendar/challenge component slice (2026-12-19): added an
  importable monthly `CalendarChallengeCard` under
  `ui/lib/home/calendar_challenge/`; it is not wired into Home. Dates, active
  count, challenge content, difficulty label, countdown, state, and callbacks
  are inputs. Empty challenge state has a retry action. `flutter analyze` and
  `flutter test` pass. Calendar/challenge renders are at
  `/tmp/opencode/codedeck-preview/calendar_challenge_desktop.png` and
  `/tmp/opencode/codedeck-preview/calendar_challenge_mobile.png`. The complete
  preview harness still reports the existing mobile `ContinuePracticeCard`
  16px overflow on the background previews; the new component previews pass.
- Follow-up visual fix (2026-12-19): replaced the card's icon-font dependencies
  with custom-painted glyphs, rounded connected activity bands into a pill, and
  centered the challenge CTA label with its trailing arrow. `flutter analyze`
  and `flutter test` pass; the component preview renders with visible glyphs.
- Reusable StreakCard slice (2026-12-20): added `ui/lib/home/streak/` with
  caller-provided streak metrics and seven day states, custom flame/check
  glyphs, explicit unknown metrics, and a first-run message with an inactive
  strip. The status pill is omitted per the component spec. Added widget tests
  and desktop/mobile preview captures. `flutter analyze` and `flutter test`
  pass. The full preview test reported a 16px mobile `ContinuePracticeCard`
  overflow at that time; the new Streak captures pass at
  `/tmp/opencode/codedeck-preview/streak_desktop.png`
  and `/tmp/opencode/codedeck-preview/streak_mobile.png`.
- Continue Practice component slice (2026-12-20): added reusable
  `ui/lib/home/continue_practice/` with caller-provided attempts, a three-row
  limit, responsive action label, difficulty/time metadata, and honest empty
  state; Home supplies no attempts until the data API is wired. Added widget
  coverage and desktop/mobile captures at
  `/tmp/opencode/codedeck-preview/continue_practice_desktop.png` and
  `/tmp/opencode/codedeck-preview/continue_practice_mobile.png`.
  `flutter analyze`, `flutter test`, and the full render preview suite pass;
  the previously recorded mobile overflow did not recur.
- Home content layout slice (2026-12-20): Home now composes the reusable stats,
  streak, monthly calendar/challenge, and Continue Practice cards. Desktop uses
  the 65/35 two-column layout with equal-height lower cards and a full-height
  calendar/challenge panel; mobile stacks the four cards in the specified order
  at 12px spacing. The compact calendar header wraps its month controls to
  avoid phone-width overflow. `flutter analyze`, `flutter test`, and the full
  preview render suite pass; Home captures are included in the background
  previews under `/tmp/opencode/codedeck-preview/`.
- Full-app preview font fix (2026-12-20): the background preview helper now
  loads bundled Geist and JetBrains Mono before rendering, so Home captures
  show readable text. Preview suite, `flutter analyze`, and `flutter test` pass.
- Home desktop split follow-up (2026-12-20): changed the desktop columns from
  65/35 to 70/30 to give stats and practice panels more width. Updated the Home
  layout spec; mobile stack is unchanged. `flutter analyze`, `flutter test`,
  and the preview suite pass. Refreshed captures:
  `/tmp/opencode/codedeck-preview/background_desktop_dark.png` and
  `/tmp/opencode/codedeck-preview/background_phone_dark.png`.
- AppShell slice (2026-12-20, `ui/specs/app_shell.md`, C25): added
  `ui/lib/shell/` (top bar, 64/240px sidebar, custom-painted glyphs,
  collapsed/expanded hover/active/selected states, tooltips, profile entry,
  mobile navigation) using caller-provided `ShellStatus` (nullable streak/sync
  plus online/offline). Home passes explicit placeholders (`--`, `NOT SYNCED`,
  OFFLINE) until data is wired; removed `_HomeFooter` and the old desktop
  `WorkspaceRail`. Flattened `CodeDeckBackground` to `#09090B` and removed grid
  tokens/`CodeDeckGrid`; updated `DESIGN-CONCEPT.md` and `DECISIONS.md` C25.
  Added `flutter_svg` and `ui/assets/logo.svg` + `wordmark.svg`. Split shell
  tests into `app_top_bar_test.dart`, `app_sidebar_test.dart`, and
  `home_shell_test.dart`. Refreshed required checks: `flutter analyze` clean,
  `flutter test` 26 passed, preview suite 17 passed. Shell captures:
  `/tmp/opencode/codedeck-preview/app_shell_expanded.png`,
  `app_shell_collapsed.png`, `app_shell_header_online.png`,
  `app_shell_header_offline.png`,
  `app_shell_header_placeholders.png`.
- AppShell hover fix (2026-12-20): constrained sidebar tooltip overlays with
  `Positioned(left: 0, top: 0)` so they shrink-wrap beside the hovered item
  instead of filling the Overlay; synced tooltip overlay on init/update;
  reset collapsed/expanded hover flags when mode changes; scoped the collapsed
  logo hover region to the mark/button. Added regression tests for small
  tooltip bounds, initial-visible/message updates, hover exit, and
  collapse/expand cycles. `flutter analyze` clean, `flutter test` 29 passed,
  preview suite 17 passed.
- Mobile header update (2026-12-20): compact `HomeHeader` removes the search
  field and uses the shared `ConnectivityStatusPill` (`OFFLINE` placeholder
  from `ShellStatus.unavailable`) plus the shell flame glyph; Home passes the
  same status source to mobile and desktop. Added `home_header_test.dart`;
  `flutter analyze` clean, `flutter test` 31 passed, preview suite 17 passed.
  Refreshed phone preview: `/tmp/opencode/codedeck-preview/background_phone_dark.png`.
- Leaderboards parity port (2026-12-20, skillrack-cli `be23720`): added the
  daily DC/DT boards (`--type dailychallenge|dailytest`, table
  `j_id_40:statustbl`, `[pic, name, count, college, branch]` row shape), rank is
  now the global `data-ri + 1` with no page offset, `--rows` is enforced at the
  datatable's 100-row page size, and a `<redirect` partial reports the
  expired-view message. Added daily-board, global-rank, rows-enforcement and
  redirect mock tests; `cargo test -p codedeck-site` (20 live-flow tests),
  clippy `-D warnings` and fmt pass.
- Solver generated code-field port (2026-12-20, skillrack-cli `72c3a53`):
  `find_code_field` collects named textareas with `#codediv` nesting, prefers
  `txtCode` and otherwise uses the daily page's generated field; snapshot,
  Save and Run payloads now post `editor.code_field` instead of the hardcoded
  `txtCode` (the test-only `find_txtcode` wrapper stays for Learn summaries).
  Added the daily editor fixture plus run/save mock tests that assert the
  generated field is posted; all site tests, clippy and fmt pass.
- Daily Challenge/Test port (2026-12-20, skillrack-cli `72c3a53`): new
  `crates/site/src/daily/` (kind/route models, gate + completed-card +
  challenge parser, captcha unlock reusing the solver entry) and CLI
  `daily show|open|solve` (`--kind DC|DT`, captcha and solve options shared
  with the solver). Added `ErrorCode::Daily` (gate carries
  `{required, solved}`, completed carries `{kind}`) and exported
  `CaptchaOptions`. `mp1`/blur is never sent and the page is never mirrored.
  Added `offline_daily.rs` plus open/completed/gate/solve mock tests; a real
  `daily solve` run submits today's attempt and still needs explicit approval
  (not run here).
- Medals parity port (2026-12-20, skillrack-cli `248f9b7`): student paging
  moved to `crates/site/src/medals/students.rs`, and the `rows`/`rowCount`
  regexes now read only the `rptbl_s` widget config (a second datatable on the
  page no longer leaks its values); the initial GET stays guarded by
  `get_text` and has an expired-session mock test. Updated the medals fixture
  with a decoy datatable; all site tests, clippy and fmt pass.
- Level-1 course-page reuse (2026-12-20, skillrack-cli `b6e5f47`):
  `learn::open_chapter` takes an optional pre-fetched page and `problems::api`
  fetches the course page once per Level-1 list/detail call instead of twice.
  Added a mock test that asserts the 4-request sequence. The upstream dead
  paginator branch (`first // rows + 1 if rows else 1`) does not exist in the
  single-walk `ProblemPages`, so that half needed no change.
- Session cookie tolerance (2026-12-20, skillrack-cli `c7772f6`):
  `cookies.json` is parsed record by record, so one malformed saved cookie is
  skipped with a stderr warning instead of silently discarding the whole file;
  added unit tests for mixed valid/malformed records and a non-array payload.
  The dropped `login_and_identify` has no Rust equivalent (dead Python code).
- Data-safety fixes (2026-12-20, audit): `char_window` snaps Level-1 statement
  excerpts to UTF-8 boundaries (was a byte-slice panic); credential writes
  refuse a corrupt/unreadable file (`read_json_object_checked`) instead of
  rewriting it from `{}`; `write_private_atomic` only restricts a parent
  directory it creates and names temp files with pid+sequence;
  `codedeck-fs::lock_file` (std advisory lock) now serializes state and
  credential read-modify-write across processes. Workspace MSRV raised to
  1.89 for std file locking; let chains applied where clippy requires them.
  `cargo test --workspace`, clippy `-D warnings` and fmt pass.
- Silent-truncation fixes (2026-12-20, audit): problem dedupe now keys only
  known ProgramIDs (`keep_problem`; unknown rows are never dropped and never
  trip the repeated-page guard), `post_datagrid_page` fails when the requested
  table update is missing (`update_value_checked`) instead of reading it as an
  empty page, and the medals rptbl config regex is DOTALL so a multiline
  widget script still scopes to its own datatable. Added dedupe, missing-update
  and multiline-config regression tests.
- Site logic/cleanup batch (2026-12-20, audit): shared `CAPTCHA_FIELD` /
  `is_captcha_gate` and `exactly_one_selector` helpers; one session-expired
  check; the solver reuses the fetched Level-1 course page; the run flow has
  one Run-button accessor, one blank validation and one ViewState set; the
  problem walker keeps its current page when a fetch fails (retry-safe);
  missing paginator config now errors instead of truncating; the crawl threads
  each fetched page down the chain instead of re-fetching parents per set and
  its cache key includes host/account; the catalogue cache checks the pretty
  bytes it writes; medals pages are bounds-checked against the row count;
  resume failures warn like the reference; `--timeout` rejects non-finite
  values; removed dead `page_number`, the unused `zeroize` dep and
  `ErrorCode::Http`; deduped `pf_list`; the filter fallback derives from the
  table id. The exact-class title check was kept (ribbon labels must not
  match). Workspace tests, clippy `-D warnings` and fmt pass.
- Core/http/runtime batch (2026-12-20, audit): the GET coalescer never hands
  a cancelled request to a fresh caller; response bodies stream with a 64 MiB
  cap and are shared via `Arc<[u8]>`; form payloads use their own constants
  and one shared POST path; the HTML text walk is iterative (no unbounded
  recursion) and the dead textarea branch is gone; the partial poll-id scan
  keeps looking after a malformed marker; job registries prune old terminal
  entries; page-size 0 is an `InvalidInput` API error; state mutations no
  longer return full snapshots (`apply` -> `()`, attempts via
  `record_attempt`) and the bridge drops a redundant clone; the empty
  `codedeck-crawl` crate is deleted. Workspace tests, clippy `-D warnings`
  and fmt pass.
- Site polish batch (2026-12-20, audit): one captcha-save helper shared by
  problems show and daily show; cookie records upsert through one function and
  `Max-Age` now sets a real expiry that is enforced when loading; `connect`
  uses `SiteClient::from_saved`; solver entry keeps the original error code
  and details instead of rewriting them as `Solver`; `medals --filter` rejects
  combining with `--students/--page/--all`. Added cookie-expiry and
  unit-select-id sensor tests.
- File-ceiling splits (2026-12-20, audit): `site/leaderboards.rs` (307) is
  now `leaderboards/{mod,board,parse}.rs` (165/84/82), `site/client.rs` (356)
  is `client.rs` + `client/requests.rs` (188/183), and `site/solver/editor.rs`
  (373) is `editor.rs` + `editor_text.rs` (227/156). Public re-exports are
  unchanged; workspace tests, clippy and fmt pass.
- Core content split (2026-12-20, audit): `core/content.rs` (1012) is now
  `content/{mod,corpus,parse,search,tests}.rs` (235/265/213/169/158), one
  concern per file; the bundled-corpus include path and cross-module
  visibility were adjusted and `cargo fix` pruned the moved imports. Core
  tests, workspace clippy and fmt pass.
- Stats code-report parity (2026-12-20, skillrack-cli `15b62f7`): the code
  summary parses the site's comma-joined per-set challenge list and reports
  the summed total; the `stats code` list now presses each row's real global
  View button (`tbl:<index>:j_id_3y`) and attaches the per-test summary, and
  `fetch_code_summary` validates the row and reuses the fresh ViewState.
  Added comma-total and per-row-button mock tests. The crawl index commit
  (`21aa3ab`) needed no port: category/track indices are already in the Rust
  catalogue output.
- Architecture Phase 0 UI (2026-12-20): `CalendarChallengeData`/`ChallengeDifficulty`
  and `ContinuePracticeAttempt` moved out of widget files into their feature model
  files (re-exported for compatibility), and the calendar/date helpers moved from
  `calendar_month_view.dart`/`calendar_date_grid.dart` into pure
  `calendar_math.dart`. `flutter analyze` clean, `flutter test` 33 passed.
- Architecture Phase 0 Rust (2026-12-20): added `crates/site/src/ids.rs` as the
  single registry for JSF paths, field names, form markers, datatable ids and
  time-analysis inputs, and migrated the client/session/profile/problems/
  solver/stats/medals/leaderboards/daily features to it (no behavior change).
  Site tests, workspace clippy and fmt pass.
- Architecture Phase 0 parsers (2026-12-20): `parsers/html.rs` (525) split into
  `html/{mod,parse,text,token}.rs` (118/100/130/207) with the public API
  unchanged (`parse_html` re-exported). Workspace tests, clippy and fmt pass.
- Architecture Phase 0 captcha (2026-12-20): `captcha/lib.rs` (344) split into
  `lib.rs` (public API), `decode.rs` (glyph segmentation + arithmetic) and
  `bands.rs` (column-band extraction), with `tests.rs` separated.
  Workspace tests, clippy and fmt pass.
- Architecture Phase 0 runtime (2026-12-20): split the runtime modules by
  concern - `state_store/{mod,file,mutations,tests}.rs`,
  `content_store/{mod,models,archive,tests}.rs`,
  `jobs/{mod,events,context,prune,registry,worker,tests}.rs` (worker lifecycle
  extracted from `spawn`) and `api/{mod,errors,tests}.rs`. `credentials.rs`
  stays whole as scoped by the approved plan. Every file is now under the
  250-line ceiling; workspace tests, clippy and fmt pass.
- Architecture Phase 1 UI state (2026-12-20): the calendar card's 16 props are
  now `CalendarChallengeViewState` + `CalendarChallengeActions` (nullable
  actions disable controls instead of no-op callbacks), models live in their
  feature model files, and `HomeController` (ChangeNotifier) owns the rail,
  calendar month and selected date, consumed through `ListenableBuilder`.
  Added `home_controller_test.dart`; `flutter analyze` clean, `flutter test`
  35 passed.
- Architecture Phase 1 primitives (2026-12-20): added `design/primitives.dart`
  (`CodeDeckSectionHeader`, `CodeDeckPill`) and `home/difficulty.dart`
  (one difficulty palette + `DifficultyBadge`), used by the stats, streak,
  calendar, challenge and continue-practice panels; `StatsMetricTile` gained
  `leading`/`footer` so `StatsSolvedMetric` composes it instead of duplicating
  the tile shell. `flutter analyze` clean, `flutter test` 35 passed.
- Architecture Phase 1 board registry (2026-12-20): `BoardKind` is now a handle
  to a row in the `BOARDS` spec table (key, path, table id, daily row shape), so
  adding a leaderboard is one row instead of five match arms; the live suite's
  stale 20-row board fetch was corrected to the enforced 100. Site tests,
  workspace clippy and fmt pass.
- Architecture Phase 1 CLI catalogue (2026-12-20): one `COMMANDS` table now
  drives the help text, dispatch goes through a `Command` enum (exhaustive
  match), and a test asserts every documented command dispatches and names are
  unique. Site tests, clippy and fmt pass.
- Architecture Phase 1 frontend (2026-12-20): the companion menu now exposes
  Daily Challenge/Test (`daily show --kind DC|DT`) next to the existing
  entries. Frontend tests pass.
- Architecture Phase 2 layering (2026-12-20): `site/src/platform/` now owns the
  transport/session/persistence primitives (`client`, `config`, `credentials`,
  `forms`, `partial`, `session`, `time`) and the feature modules sit beside it;
  `lib.rs` re-exports the same public API. A unit test scans the platform
  sources and fails if any imports a feature module. Site tests (16 lib), the
  layering sensor, workspace clippy and fmt pass.
- Architecture Phase 2 feature splits 1/4 (2026-12-20): `medals/parse.rs` (277)
  → `medals/parse/{mod,students}.rs` (177/114) and `stats/mod.rs` (256) →
  `stats/mod.rs` + `stats/code.rs` (91/176). Site tests, clippy and fmt pass.
- Architecture Phase 2 feature splits 2/4 (2026-12-20): `platform/session.rs`
  → `session/{mod,auth}.rs` (110/161), `solver/entry.rs` →
  `entry/{mod,captcha,flows}.rs` (25/173/103) and `solver/run.rs` →
  `run/{mod,custom,request}.rs` (121/57/138). Site tests, clippy and fmt pass.
- Architecture Phase 2 feature splits 3/4 (2026-12-20): `problems/paging.rs` →
  `paging/{mod,lists,find,tests}.rs` (201/51/67/37) and
  `problems/learn/parse.rs` → `learn/parse/{mod,lesson,tests}.rs`
  (162/173/22). Site tests, clippy and fmt pass.
- Architecture Phase 2 feature splits 4/4 (2026-12-20): `problems/parse.rs` →
  `parse/{mod,lists,detail}.rs` (22/188/108), with the four near-identical
  card loops folded into one `cards` helper. `tools/ci.sh rust` passes.
- Architecture Phase 3 CLI split (2026-12-20): the `codedeck-skillrack`
  binary and its command modules moved to the new `crates/site-cli` crate
  (`codedeck-site-cli`); `codedeck-site` is now a pure backend library and
  exposes the operations the CLI needs (problem listing/detail/harvest/crawl,
  catalogue cache, board, medals, stats summary, solver entry, session
  connect/storage snapshot, saved cookies). The binary name is unchanged for
  the frontend. `DECISIONS.md` C26 records the split and the deferred bridge
  extraction (codegen toolchain unavailable; bridge surface unchanged).
  Workspace tests, clippy and fmt pass.
- UI cleanup batch 1 (2026-12-20, audit): deleted the dead 446-line cluster
  (`home/challenge_calendar_card.dart`, `home/calendar_days.dart`,
  `home/home_cards.dart`, the `calendar_challenge.dart` barrel), removed a
  redundant Home ternary and the stats `Builder`, fixed the double
  `DateTime.now()` month init, the streak BEST sentinel, reused
  `calendarIsActive`, replaced magic glyph angles with `math.pi` expressions,
  and switched the continue-practice arrows to `Icons.arrow_forward`.
  `flutter analyze` clean, `flutter test` 31 passed.
- Shell state fixes (2026-12-20, audit): the collapsed sidebar logo is now a
  tappable, labelled control (touch/keyboard can expand without hover);
  collapsed nav rows expose a semantics label; the tooltip only re-syncs when
  `visible`/`message` change and disposes its `OverlayEntry`; the nav list
  scrolls instead of overflowing under short windows. Added a no-hover expand
  test; `flutter analyze` clean, `flutter test` 32 passed.
- Card correctness batch (2026-12-20, audit): added the shared
  `design/panel.dart` and used it in the stats, streak, continue-practice and
  calendar-challenge cards; the month grid uses calendar-day arithmetic
  (DST-safe); date cells track a selected date (wired from Home, with the
  unavailable message naming it); Retry is hidden when there is no retry
  action; the Solve button label ellipsizes instead of overflowing; `InkWell`
  taps sit on a transparent `Material` so splashes are visible. Responsive
  checks stay on `MediaQuery` because the approved equal-height desktop layout
  needs `IntrinsicHeight`, which cannot query `LayoutBuilder` intrinsics (now
  documented in `home_content_layout.dart`). `flutter analyze` clean,
  `flutter test` 33 passed.
- UI theme/widget batch (2026-12-20, audit): split `theme.dart` into
  `theme.dart` (135) + `theme_text.dart` + `theme_buttons.dart`, sharing one
  button `TextStyle`; removed the double glyph dispatch (the main painter now
  calls the five navigation painters directly, no `default`); extracted the
  shared `StreakCounter` used by the top bar and the mobile header (streak is
  nullable and renders `--` instead of a false `0`); gave the mobile header a
  named height constant. Added a collapsed-sidebar semantics assertion.
  `flutter analyze` clean, `flutter test` 33 passed.

## Next action

Phase 2/3 refactor (see `DECISIONS.md` C24) progress (done/safe):
- Phase 1 safe deletions (`d271f45`).
- Shared atomic writes via `codedeck-fs` (`eb46951`).
- `expand_home`/time unified (`2f4e82b`, `b8068b1`).
- Level validation unified (`91e4ad6`); level-1 path difference preserved.
- CLI target parsing unified (`fad3620`), `set_field` unified (`55a1459`).
- Session probe merged (`ae6872b`), solved/board selectors typed (`dbd5830`).
- Language matcher shared (`71670ed`).
- Mock-transport tests (`crates/site/tests/live_flows.rs`): leaderboard/medals
  read+pagination, solved GET+POST, problem-list nav chain + pagination POST,
  score-analysis GET, code-report paging POST.
- Live suite (`crates/site/tests/live_suite.rs`, opt-in via
  `CODDECK_LIVE_ACCOUNTS_FILE` + `--ignored`): logs into real verified accounts
  in parallel tasks (paced by the shared queue) and runs read-only probes
  (identity, leaderboard, solved, medals, mcq stats, score analysis). Final
  full run: 58/58 accounts passed. Along the way: fixed identity parsing for
  `NAME (DD.MM.YYYY)-ROLL@COLLEGE` / VEC-style rolls, and capped concurrency +
  one login retry for site-side bounced logins.
- H1 partial: `SiteClient::get_text/post_text` delegate to
  `codedeck_http::HttpClient` (shared queue/retry/coalescing) with cookie-header
  capture; raw reqwest get/post_form remain for session/login raw-response flows.
- H4 done: problem paging is a single-walk `ProblemPages` iterator.
- H2 intentionally not forced: `site::credentials` keeps skillrack-cli-compatible
  format (C23); `runtime::CredentialStore` is a different secret-store abstraction.

Mock coverage is now complete for the main flows (17 tests in
`live_flows.rs`): leaderboard/medals read+pagination, solved, problem nav +
pagination, score analysis, code-report paging, solver run (terminal + poll) and
save, expired-view and session-expiry detection, MCQ detail and time analysis
POSTs. Workspace total: 109 tests.

Also done: M12 JSF partial-field constants live in `codedeck_http`
(`PARTIAL_AJAX/SOURCE/EXECUTE/RENDER/BEHAVIOR_EVENT`, `submit_field`);
oversized files split for learn, solver run (poll/lang), stats parse
(score/time) and profile; the Python frontend package is in `frontend/`
(invokes the CLI, InquirerPy/fuzzy prompts, renders JSON; 9 offline tests via
`tools/ci.sh python`).

Remaining (optional): solver custom-test toggle mock coverage, M14 medals
out-of-range page behavior (deliberate change), and any further live-suite
extension. The untracked UI files are now committed individually; `rough_drafts_ui/`
and `.vscode/` are gitignored.

- Batched live suite scaffold (2026-12-20, `crates/site/tests/live_suite.rs`
  + `crates/site/tests/live_suite_support/`): opt-in `#[ignore]` runner now
  supports 8 read-only batches plus a gated mutations batch. Each selected
  batch runs a mandatory login/authenticated/identify phase for its assigned
  accounts, then its feature area (profile+resume, programming levels through
  detail/crawl, Level-1 learn/solved, editor/solution read-only, leaderboards,
  medals, stats, daily DC/DT). Accounts are round-robin partitioned across the
  active layout (58 accounts -> 8 read-only batches; login+feature executions
  108 total; 51 definitions). Runs share the global polite queue, honour
  `CODDECK_LIVE_BATCH`/`CODDECK_LIVE_CONCURRENCY`, write secret-free JSON +
  Markdown notes to gitignored `logs/live-suite` (override
  `CODDECK_LIVE_REPORT_DIR`), and keep captcha images outside the repo.
  Offline tests cover plan counts, password/label helpers, partition, and
  report formatting. `tools/ci.sh rust` passed (146 passed, 0 failed, 2
  ignored live tests). Read-only live run executed with all 58 accounts and
  then fixed; see the receipt below. Mutations remain gated behind explicit
  `CODDECK_LIVE_MUTATIONS=1` approval and were not run.
- Batched live suite full read-only run + fixes (2026-12-20): first run
  exposed 5 failures (103/108): daily pages for `113***050` were a pending
  Daily Challenge User Agreement, and multi-page problem detail for
  `113***191` failed because `ProblemPages` prefetched the next page before
  returning the current page's ViewState. Fixes: `parse_daily` now classifies
  the agreement page as `ErrorCode::Daily` details `{agreement:true, kind}`
  without accepting it; the daily live batch reports pending agreement as a
  read-only state; `ProblemPages::next_page` yields each page lazily with its
  own ViewState and fetches the next page only on the following call (new
  `offline_paging.rs` regression tests); `discover_problem` searches usable
  sets across levels 2-6; solver live batch accepts an opened editor with no
  View Solution exposed (current site pages expose none for probed sets; the
  word "solution" is absent from live editor HTML). KICKSTART `cttbl:N:j_id_55`
  is the Save Feedback button, not a set-open control, so `SET_BUTTON_RE`
  stays unchanged and never clicks it. Verification: `tools/ci.sh rust`
  passed; targeted solver + daily re-runs passed; full read-only run
  `crates/site/logs/live-suite/run-20261220T153223.{json,md}` (and
  `latest.*`) = **108 passed, 0 failed** across 8 batches / 58 accounts.
  Remaining gap: mutation batch is intentionally unrun; agreement acceptance
  and other mutating actions still require explicit approval.

## Sources of truth

- Rules and design-source boundaries: `AGENTS.md`
- Decisions and milestone scope: `DECISIONS.md`
- Functional contract: `FUNCTIONAL-BRIEF.md`
- Visual contract and approved Figma link: `DESIGN-CONCEPT.md`
