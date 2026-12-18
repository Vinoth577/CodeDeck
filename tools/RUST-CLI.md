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
The CLI has no live mode. A future read-only live smoke tool needs a separately
approved scope and a session adapter; it must not add run or submit operations.

## Verification performed

- `cargo check -p codedeck-runtime --bin codedeck-smoke` — passed.
- `cargo clippy -p codedeck-runtime --bin codedeck-smoke -- -D warnings` — passed.
- `--help` displayed the documented flags.
- Bundled-corpus search returned problem `10167`, and local bookmark add/list
  round-tripped through a temporary JSON file.
- Workspace test totals are in `../docs/milestones/M9-VALIDATION.md`.
