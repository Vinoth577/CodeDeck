# M5 — Local state and storage validation

Updated: 2026-12-18

## Contract

M5 follows `DECISIONS.md` C14 and `../design/ui-ux-plan.md` §7. Domain records and the
`StateRepository` trait live in `codedeck-core`; `JsonStateStore` owns file I/O
in `codedeck-runtime`. The persisted schema is version 1. It contains attempts,
bookmarks, notes, drafts, the user's site status, local activity dates, and
typed settings. JSON is the current backend; no SQLite or credential storage is
used.

Every record is keyed by `CorpusId`. `SiteStatus::Unknown` is the default and
is represented by a missing status-map entry. Search can use that map for
result badges and status facets without conflating site state with corpus
solution trust. `NotSolved` includes both attempted and unknown items.

Attempts keep a store-generated ID and UTC millisecond timestamp, plus the
caller-supplied local calendar date for streak calculations. Current streak
starts today when active, otherwise yesterday when active, and counts
consecutive active days. Calendar ranges are inclusive. Empty notes delete;
empty drafts remain valid. Settings include appearance, default language, and
an optional local reminder time in `HH:MM` form.

Each mutation reads and validates the current schema, applies one typed change,
validates the full state, writes and syncs a unique temporary file, then
renames it over the state file. Unsupported or malformed files return typed
errors and are left untouched. Clones of one `JsonStateStore` share a mutex so
their mutations do not lose updates. Separate store instances or processes
using the same file are not coordinated; the app should own one store instance.

## Public API

- `codedeck_core::state::{UserState, Attempt, NewAttempt, Draft, Settings,
  LocalDate, StateMutation, StateRepository, StateError}`
- `codedeck_runtime::JsonStateStore::{open, record_attempt,
  attempts_history, add_bookmark, remove_bookmark, bookmarks, get_note,
  set_note, get_draft, save_draft, delete_draft, site_status, set_site_status,
  settings, set_settings, current_streak, streak_calendar, search}`
- `codedeck_core::StateRepository::{snapshot, apply}` is implemented by the
  JSON store.
- `Corpus::search_with_site_status` consumes the separate user status map.

No UI or FFI bindings were changed. The storage interface is ready for a future
`redb` backend; this milestone only implements JSON.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The workspace test run passes all unit tests, including local-state CRUD and
reopen, concurrent mutations through store clones, invalid settings preserving
the previous bytes, corrupted/unsupported state preservation, streak date
boundaries, and saved-status search filters. M3/M4 loopback tests require local
listener permission. No live SkillRack access is used.

## Gaps

- The app-level owner must provide a stable local file path; platform path
  selection remains a runtime integration task.
- Only clones of one store instance coordinate mutations. Opening the same
  file through multiple instances or processes can race.
- User site statuses can be set locally, but no remote catalogue sync imports
  them yet; that belongs to later crawl/runtime integration.
- Reminder scheduling, daily challenge selection, analytics, and UI remain
  outside M5.
