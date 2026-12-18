# M2 validation — shared parsers

## Goal and scope

M2 ports the reference CLI's shared custom HTML/text helpers and partial
PrimeFaces response helpers. The implementation preserves the reference's
permissive, non-browser HTML behavior; it does not normalize through html5ever.
No HTTP/form flow, feature-specific problem/profile/stats/medal models, live
requests, or UI changes are included. Scope is recorded in `DECISIONS.md` C11.

## Contract

- Rust crate: `codedeck-parsers`.
- Public HTML API: `HtmlChild`, `HtmlNode`, `HtmlDocument`, `parse_html`, and
  `html_to_text`. The document API exposes tree traversal, row/cell helpers,
  card/header/description extraction, and collapsed or raw text extraction.
- Public partial-response API: `PartialResponseError`, `partial_updates`,
  `viewstate_of_partial`, `progress_text`, `result_text`, `find_poll_id`,
  `is_terminal`, and `is_success`.
- Partial updates preserve first-seen key order and use the last value for a
  repeated update ID, matching Python dictionary replacement behavior.
- Missing markup and missing view state return empty/`None` or the supplied
  fallback. Malformed partial XML returns `PartialResponseError`.
- Golden parser records add a required `operation` and optional object-valued
  `options` to the M0 manifest fields. Expected JSON is frozen from the local
  Python reference implementation. Python and Rust runners are offline.
- Success requires all parser records to match Python and frozen expected
  values, Rust workspace format/clippy/tests to pass, and all M1 captcha parity
  records to remain green.

## Deliverables

- `crates/parsers/src/html.rs`, `html_text.rs`, and `partial.rs` implement the
  shared helpers. `crates/parsers/src/lib.rs` exports the public API and unit
  checks; `crates/parsers/examples/parser_results.rs` runs parser manifests.
- `tests/golden/parsers/` contains 53 offline parity records and six trimmed
  reference markup inputs plus focused edge-case inputs.
- `tools/parsers_python_results.py` adapts the local Python implementation;
  `tools/parity.py` validates manifest records and compares result JSONL.
- Cargo workspace dependencies are `html-escape`, `quick-xml`, and `regex`;
  all are Rust-only and suitable for the mobile dependency constraint.

## Test evidence

All commands ran from the repository root on 2026-12-17:

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | Passed; 11 unit tests, 0 failures; doc tests passed |
| `python3 -m unittest discover -s tools -p 'test_*.py'` | Passed; 8 tests |
| `python3 tools/parity.py audit` | Passed; 178 fixtures registered (125 captcha, 53 parser) |
| Python parser adapter + Rust `parser_results` example + parity compare | Passed; 53/53 matched Python, Rust, and expected |
| Python captcha adapter + Rust `captcha_results` example + parity compare | Passed; 125/125 matched Python, Rust, and expected |
| `git diff --check` | Passed |

The parser parity commands were:

```sh
/home/karthi/Projects/skillrack-cli/.venv/bin/python \
  tools/parsers_python_results.py \
  --reference-root /home/karthi/Projects/skillrack-cli \
  tests/golden/parsers/manifest.json > /tmp/codedeck-parsers-python.jsonl
cargo run --quiet -p codedeck-parsers --example parser_results -- \
  tests/golden/parsers/manifest.json > /tmp/codedeck-parsers-rust.jsonl
python3 tools/parity.py compare \
  --manifest tests/golden/parsers/manifest.json \
  --python-results /tmp/codedeck-parsers-python.jsonl \
  --rust-results /tmp/codedeck-parsers-rust.jsonl
```

The fixture set covers reference pages/detail markup, entities, malformed
nesting, partial XML updates and errors, missing ViewState fallback, poll ID
variants, progress and result text, and terminal/success markers. It
intentionally does not claim coverage of every feature parser in the reference
CLI.

## Known limits

- The HTML parser is intentionally small and is not a full HTML5 parser. Its
  tested behavior follows the custom reference helpers and current fixtures.
- Six checked-in markup inputs are trimmed from local reference test fixtures;
  other records use focused synthetic strings. There is no live-site data.
- Parsers for full problem/profile/stats/medal models and HTTP/form requests
  remain future work.
