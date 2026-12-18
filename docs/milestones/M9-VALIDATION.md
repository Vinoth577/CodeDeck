# M9 — Flutter/Rust bridge foundation

Updated: 2026-12-18

## Contract

M9 follows `DECISIONS.md` C17. Rust runtime, Dart runtime, and generator are
pinned to flutter_rust_bridge 2.13.0; codegen and Dart runtime versions must
match. The standalone `ffig/` Dart package holds generated code and stays
separate from the frozen Flutter app.

The opaque `ApiHandle` exposes offline corpus search, statement and solution
lookup, corpus commit, local bookmarks and notes, plus path-only captcha. IDs
cross as strings; bridge DTOs contain only explicitly selected fields. Invalid
IDs produce a stable `InvalidInput` `ApiError`. The generated module is the only
runtime module allowed to contain FFI `unsafe`; all handwritten code remains
under `deny(unsafe_code)`.

## Generation

Install the pinned tools:

```sh
cargo install --version 2.13.0 --locked flutter_rust_bridge_codegen
cargo install --version 1.0.130 --locked cargo-expand
cd ffig && dart pub get
```

Then run `tools/generate_bridge.sh` from the repository root. The generator
configuration is `flutter_rust_bridge.yaml`; generated Rust lands in
`crates/runtime/src/frb_generated.rs` and generated Dart lands in
`ffig/lib/src/rust/`. `ffig/lib/codedeck_ffig.dart` is the package entrypoint.

## Verification

- Generator 2.13.0 completed successfully; generated Dart records 2.13.0.
- `cargo fmt --all -- --check` — passed.
- `cargo clippy --workspace --all-targets -- -D warnings` — passed.
- `cargo test --workspace` — **52 passed, 0 failed** (captcha 4, core 13,
  HTTP 9, parsers 4, runtime 22; crawl 0).
- `cargo build -p codedeck-runtime --target x86_64-unknown-linux-gnu` — passed,
  including the generated `cdylib` link.
- From `ffig/`, `dart format --output=none --set-exit-if-changed lib` — 6 files,
  0 changes; `dart analyze` — no issues found, with
  `ANALYZER_STATE_LOCATION_OVERRIDE=/tmp/codedeck-dart-analyzer-state` set to
  keep analyzer state out of the read-only shared Dart home.
- `git diff --check` passed; `ui/` has no diff.

Runtime tests exercise the bridge handle against bundled corpus and temporary
local JSON state. No Dart-to-native runtime call, mobile build, host secure
storage callback, job stream, run, crawl, or sync path is wired in this slice.
No live SkillRack request or account operation occurred.

## Remaining integration work

- The app still needs an approved UI integration step to depend on `ffig/` and
  initialize `RustLib`.
- Mobile secure-storage callbacks and long-running event streams still need a
  bridge adapter.
- Cross-platform library builds remain unverified; see `M8-VALIDATION.md`.
