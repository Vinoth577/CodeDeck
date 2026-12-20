# Rust validation CLI

`codedeck-smoke` is a non-interactive developer CLI over `ProductApi`. It is
local-only: no credentials, HTTP requests, real runs, or submissions are
available. It prints JSON to stdout and safe errors to stderr.

## Build and run

From the repository root:

```sh
cargo run -p codedeck-runtime --bin codedeck-smoke -- --help
cargo run -p codedeck-runtime --bin codedeck-smoke -- \
  --state-file /tmp/codedeck-state.json \
  --search "Intelligent Boy Marks" --page-size 3
cargo run -p codedeck-runtime --bin codedeck-smoke -- \
  --state-file /tmp/codedeck-state.json --statement 10167
cargo run -p codedeck-runtime --bin codedeck-smoke -- \
  --state-file /tmp/codedeck-state.json --solutions 10167
cargo run -p codedeck-runtime --bin codedeck-smoke -- \
  --state-file /tmp/codedeck-state.json --bookmark-add 10167
cargo run -p codedeck-runtime --bin codedeck-smoke -- \
  --state-file /tmp/codedeck-state.json --bookmarks
```

Supported operations are listed by `--help`: search, statement/solution
lookup, bookmark list/add/remove, note get/set, current streak, and captcha by
path. Search and lookup use the bundled corpus by default; `--content-root`
selects a local content snapshot. State operations touch only the path passed
to `--state-file`, which must be a local JSON state file, never a credential
file.

Each invocation accepts exactly one operation. State writes are local and
reversible, but the examples use `/tmp` so they do not alter a user's app data.
The skillrack CLI (`crates/site-cli`, backend in `crates/site`) has an opt-in,
read-only live suite (`crates/site/tests/live_suite.rs`) that logs into real accounts supplied at
runtime via `CODDECK_LIVE_ACCOUNTS_FILE` and runs read-only probes (identity,
leaderboard, solved list, medals, stats). It is `#[ignore]`d, never runs in CI,
prints no credentials and adds no run or submit operations:
`cargo test -p codedeck-site --test live_suite -- --ignored`.

## Argument strictness and known limits

The parser is deliberately strict so a smoke run cannot silently do something
else than asked. All violations are `usage` errors on stderr with exit code 1:

- Singleton flags (`--state-file`, `--content-root`, `--text`, `--page`,
  `--page-size`) may be given only once; a second occurrence is an error, never
  an overwrite.
- `--text` is valid only with `--note-set`; `--page`/`--page-size` only with
  `--search`. Orphan flags are errors, not ignored.
- A flag value may not start with `--` (so `--search --bookmarks` is a missing
  value, not a search for that string), and non-UTF-8 arguments are usage
  errors instead of panics.
- Corpus IDs containing whitespace (or `/`/`\\`, or empty) are invalid;
  unknown-but-well-formed IDs return `{"value": null}` / `[]` for statement
  and solutions lookups.
- Malformed, empty, or unsupported-version state files are `state` errors;
  error messages never contain file paths or stored contents.

Known limit: state mutations are serialized within one process/store
instance (C14), but two CLI processes writing the same state file at the same
moment can lose one update (load-modify-replace race; no inter-process lock).
Run state-writing CLI commands sequentially. This does not affect the app,
where a single `ProductApi` instance owns the store.

## Verification performed

- `cargo check -p codedeck-runtime --bin codedeck-smoke` — passed.
- `cargo clippy -p codedeck-runtime --bin codedeck-smoke -- -D warnings` — passed.
- `--help` displayed the documented flags.
- Bundled-corpus search returned problem `10167`, and local bookmark add/list
  round-tripped through a temporary JSON file.
- Edge-case battery (2026-12-18, offline `/tmp` harness, 111 invocations):
  pagination bounds, empty/whitespace/unicode/overlong queries and IDs,
  invalid and leap-year dates, duplicate/orphan/missing/flag-like values,
  page-size 0/negative/float/overflow, non-UTF-8 argv, captcha
  missing/dir/non-PNG/empty, and malformed/empty/wrong-version/read-only/
  directory state files. Every case exited 0 or 1 (no panics), successes
  printed only JSON to stdout, failures printed one-line
  `{"code":...,"message":...}` JSON to stderr with no paths or stored data
  leaked. The durable subset lives in `crates/runtime/tests/smoke_cli.rs`.
- Workspace totals: 101 tests passing (`cargo test --workspace`), with
  `cargo fmt --all -- --check` and
  `cargo clippy --workspace --all-targets -- -D warnings` clean. Earlier
  milestone totals and the bridge receipt are summarized in `../HANDOFF.md`
  and `../DECISIONS.md` C17.
