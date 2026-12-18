# tools — parity harness

## CI sensors

`tools/ci.sh` runs the shared sensor suite; `.github/workflows/ci.yml` calls it
from GitHub Actions. The script is forge-agnostic, so a future GitLab pipeline
only needs to call the same subcommands.

The `flutter` sensor runs `tools/check_ui_navigation_scope.py` before Flutter
tests. Every workspace destination in `ui/lib/widgets/workspace_navigation.dart`
must name a matching screen section from `FUNCTIONAL-BRIEF.md`. The check rejects
navigation entries for tabs, overlays, and ambient UI. Add a screen section to
the functional brief before adding it as a destination.

```sh
tools/ci.sh rust
tools/ci.sh python
tools/ci.sh flutter
tools/ci.sh ffig-freshness
tools/ci.sh all
```

Set `FLUTTER_BIN` when Flutter is not on `PATH`. CI pins Flutter 3.50.3 and
Python 3.12; the Rust and Flutter jobs use stable Rust with `rustfmt` and
`clippy`. The Flutter sensor tests/analyzes the app, builds the Linux bundle,
checks navigation scope, runs an offline Rust bridge search smoke check, and
analyzes `ffig/`.

`tools/ci.sh ffig-freshness` runs `tools/check_bridge_freshness.sh`: it copies
the tree to a scratch directory, runs `tools/generate_bridge.sh`, and fails if
checked-in `frb_generated.rs` or `ffig/lib/src/rust/` differs. It requires
`flutter_rust_bridge_codegen` 2.13.0 and `cargo-expand` 1.0.130; run
`cd ffig && dart pub get` first when that package config is absent.

`parity.py` is the M0 offline manifest checker and result comparator. It uses
only the Python standard library and never calls the network or executes either
implementation.

From the repository root:

```sh
python3 tools/parity.py audit
python3 tools/parity.py compare \
  --manifest tests/golden/parsers/manifest.json \
  --python-results /path/to/python-results.jsonl \
  --rust-results /path/to/rust-results.jsonl
python3 -m unittest discover -s tools -p 'test_*.py'
```

Result files are JSON Lines, one record per fixture: `{"id":"...",
"value":...}`. Both files must contain exactly the manifest IDs. By default,
Python and Rust values must both match manifest `expected`. A fixture may
provide `expected_rust` only with a non-empty `review_reason`; Python still has
to match `expected`, while Rust has to match the reviewed Rust value. The
checker reports the number of reviewed deviations separately. Missing, extra,
duplicate, malformed, or mismatched records fail with a nonzero exit. M0
established the offline harness; M1 added captcha fixtures and parity; M2 added
shared HTML/text/partial-response parser fixtures and parity; M4 added corpus
search rankings.

For the M1 captcha corpus, the reference adapter is run with the Python
environment that has Pillow installed:

```sh
/path/to/python-with-pillow tools/captcha_python_results.py \
  --reference-root /path/to/skillrack-captcha-solver \
  tests/golden/captcha/images > /tmp/captcha-python.jsonl
cargo run --quiet -p codedeck-captcha --example captcha_results -- \
  tests/golden/captcha/images > /tmp/captcha-rust.jsonl
python3 tools/parity.py compare \
  --manifest tests/golden/captcha/manifest.json \
  --python-results /tmp/captcha-python.jsonl \
  --rust-results /tmp/captcha-rust.jsonl
```

The reference labels and metadata are not needed by the runner and are never
copied into CodeDeck.

For M2 parser parity, use the reference CLI's local Python environment (which
has its parser dependencies installed), then run from the repository root:

```sh
"/path/to/skillrack-cli/.venv/bin/python" tools/parsers_python_results.py \
  --reference-root /path/to/skillrack-cli \
  tests/golden/parsers/manifest.json > /tmp/parsers-python.jsonl
cargo run --quiet -p codedeck-parsers --example parser_results -- \
  tests/golden/parsers/manifest.json > /tmp/parsers-rust.jsonl
python3 tools/parity.py compare \
  --manifest tests/golden/parsers/manifest.json \
  --python-results /tmp/parsers-python.jsonl \
  --rust-results /tmp/parsers-rust.jsonl
```

The parser adapter imports only the local reference implementation and reads
the checked-in fixture inputs. Both result runs are offline; neither contacts
the site. The current fixture subset is documented in
`tests/golden/parsers/README.md`.

For M4 search rankings, use the local `skillrack-solutions` reference checkout
and the bundled corpus snapshot:

```sh
python3 tools/search_python_results.py \
  --reference-root /path/to/skillrack-solutions \
  tests/golden/search/manifest.json > /tmp/search-python.jsonl
cargo run --quiet -p codedeck-core --example search_results -- \
  tests/golden/search/manifest.json > /tmp/search-rust.jsonl
python3 tools/parity.py compare \
  --manifest tests/golden/search/manifest.json \
  --python-results /tmp/search-python.jsonl \
  --rust-results /tmp/search-rust.jsonl
```

The Python adapter forces `difflib` even if RapidFuzz is installed. Ranking
differences use explicit per-query `expected_rust` values and review reasons;
they are counted as reviewed deviations, not parity.
