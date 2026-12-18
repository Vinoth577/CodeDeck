# M1 — captcha core and golden corpus

Date: 2026-12-17. Offline work only; no live site access and no `ui/` changes.

## Public API

- `decode_expression(png_bytes: &[u8]) -> Option<String>` returns the recognized
  arithmetic expression, such as `79+1=`, or `None` for invalid/unknown input.
- `solve_captcha_png(png_bytes: &[u8]) -> Option<u32>` returns the sum or
  abstains with `None`. Numeric overflow also abstains.

The decoder reads a PNG in pure Rust, converts supported 8-bit grayscale/RGB
samples to luma, applies the reference threshold at 128, crops to the nonempty
bottom-band bounding box, segments glyphs by column runs, and matches exact
templates. It stops at `=` and validates the expression before parsing. No OCR,
network, filesystem access, or guessing is used by these APIs. The FFI remains
path-only as specified for M7.

## Corpus and privacy

`tests/golden/captcha/manifest.json` registers 125 samples:

- 120 from the local labelled corpus;
- two embedded samples from the Python reference tests;
- one synthetic expression covering every digit and operator;
- blank and truncated synthetic inputs expected to abstain.

All retained PNGs were rewritten with the top 45% cleared. An on-disk check
confirmed that region is empty for all PNG fixtures. The source labels and
metadata were not copied. Generic fixture IDs do not contain source filenames
or account identifiers.

## Test evidence

- Python reference checked the 120 original corpus labels: 120 correct,
  0 abstained, 0 wrong, 0 missing.
- Rust unit tests: 4 passed, including both sanitized embedded examples,
  complete glyph templates, all-symbol synthetic input, blank/truncated/bad
  PNG abstention.
- Python/Rust/manifest parity: **125/125 matched**.
- `cargo fmt --all -- --check` — passed.
- `cargo clippy --workspace --all-targets -- -D warnings` — passed.
- `cargo test --workspace` — passed: 7 unit tests total, 0 failed; remaining
  crate/doc-test targets ran 0 tests.
- `cargo tree -p codedeck-captcha -e normal` — decoder dependency tree contains
  only Rust crates; no native TLS/OpenSSL or C PNG library.

Exact parity commands used (the reference Python environment supplies Pillow):

```sh
/home/karthi/Projects/skillrack-cli/.venv/bin/python \
  tools/captcha_python_results.py \
  --reference-root /home/karthi/Projects/skillrack-captcha-solver \
  tests/golden/captcha/images > /tmp/codedeck-captcha-python-results.jsonl
cargo run --quiet -p codedeck-captcha --example captcha_results -- \
  tests/golden/captcha/images > /tmp/codedeck-captcha-rust-results.jsonl
python3 tools/parity.py compare \
  --manifest tests/golden/captcha/manifest.json \
  --python-results /tmp/codedeck-captcha-python-results.jsonl \
  --rust-results /tmp/codedeck-captcha-rust-results.jsonl
```

Temporary result files are written under `/tmp`; source labels are not required
by the runner.

## Limits

Fixtures cover 8-bit grayscale/RGB-compatible PNG output and the observed
two-colour captcha style. Unknown glyphs and malformed images abstain. This
does not validate device/FFI integration or every PNG color/depth variant;
those remain later integration work.
