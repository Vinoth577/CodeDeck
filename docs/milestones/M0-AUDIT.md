# M0 — baseline audit and harness contract

Date: 2026-12-17. Scope: read-only audit of CodeDeck and local references, then
an offline harness skeleton. No live site access; no changes to `ui/`.

## Contract

The authoritative contract is recorded as decision C9 in `DECISIONS.md`.
M0 supplies empty captcha/parser manifests, a dependency-free offline manifest
validator and JSONL result comparator, and this audit. It defines no Rust
captcha/parser API and implements no feature behavior. A zero-fixture result
means the harness runs, not that parity is proven.

Exact M0 deliverables are `docs/milestones/M0-AUDIT.md`, the two area manifests/readmes under
`tests/golden/`, and `tools/parity.py` with offline tests in
`tools/test_parity.py`. No new public Rust API or type is introduced. The
tool's public interface is the `audit` and `compare` CLI subcommands documented
in `tools/README.md`.

Manifest schema (version 1):

```json
{"schema_version":1,"fixtures":[{"id":"stable-id","input":"sample.html","expected":{}}]}
```

Input paths are relative to the area manifest and must resolve to files beneath
that area. Result files contain one JSONL row per ID:

```json
{"id":"stable-id","value":{}}
```

The checker validates both result sets against all fixture IDs and expected
values. Malformed manifests/results, unsafe or missing inputs, duplicate,
unknown, or missing IDs, and any value mismatch fail with a nonzero exit.
Values are compared as canonical JSON, preserving JSON type distinctions. A
manifest/audit input error returns exit 2; a parity mismatch or incomplete
results returns exit 1; exact matches return exit 0. Empty manifests and empty
result files are valid, but report zero comparisons. Expected edge cases cover
`null` abstentions, duplicate IDs, absent inputs/results, path traversal,
malformed JSON, and extra result rows.

## CodeDeck state

- Git was on `main`, clean, at `32591a2` (`docs: record backend-first M0-M8
  milestone plan and scope clarifications`) before this M0 work.
- `Cargo.toml` contains the six planned workspace crates. `core` has only
  `ProgramId` and a shared `Error`/`Result`; the other five libraries are
  module shells. `thiserror` is the only workspace dependency.
- `tests/golden/README.md` and `tools/README.md` previously described intended
  future work without fixtures or runnable tooling. No golden files existed.
- `ffig/` documents where generated bindings will go; no generated bindings
  or bridge APIs exist yet.
- `ui/` is frozen by C3 and was not changed.

## Reference repositories

- `skillrack-cli` is a substantial Python implementation with custom HTML tree
  and text extraction (`htmlutil.py`, `htmltext.py`), partial-response parsing
  (`partial.py`), problem list/detail parsing, and a local bitmap captcha
  implementation. Its tests include inline markup fixtures and two base64
  captcha samples. The repository also contains watch/Playwright code; that
  material is out of CodeDeck scope and is excluded from fixture extraction.
- `skillrack-captcha-solver` exposes deterministic PNG/expression decoding and
  abstains with `None` for unsupported input. Its README reports 120/120 on a
  labelled corpus. The Python package requires Pillow; the Rust/mobile port
  must not. The corpus has 120 PNGs plus `labels.tsv` and `meta.tsv`; none were
  copied. Samples can contain account-ID noise and require review/sanitizing.
- `skillrack-solutions` contains 938 statement files and 1,238 solution files
  under `statements/` and `solutions/`. It is the content corpus for later
  milestones, not M0 fixture input.
- All three reference repositories reported clean working trees during the
  audit. No reference repository was modified.

## Gaps and risks

- There is no Rust captcha decoder, parser behavior, Python/Rust adapter, or
  parity evidence yet; those belong to M1/M2. The M0 manifests intentionally
  contain zero samples.
- The 120-sample captcha benchmark is useful oracle evidence, but its labels
  and images must not be copied wholesale. Inspect line-one account-ID noise,
  sanitize any selected image, and keep metadata/credentials out of Git.
- Parser compatibility depends on preserving the reference's custom HTML/text
  behavior and partial-XML quirks. Replacing it with a normalizing HTML parser
  without fixture evidence would risk parity.
- The Python reference includes Playwright/watch code and Pillow-dependent
  captcha code. Neither can be introduced into CodeDeck's runtime or mobile
  dependency graph.
- The existing `ProgramId` parser accepts numeric zero; whether IDs must be
  positive is not decided by M0 and should be addressed only with evidence in
  the milestone that owns the model contract.
- M0 is Linux-hosted. Cross-platform Rust/mobile build and Flutter checks are
  not repeated here; C6 leaves non-Linux toolchains to CI or matching hosts.

## M0 exit evidence

- `python3 tools/parity.py audit` — passed; captcha 0 fixtures, parsers
  0 fixtures, 0 registered fixtures, 0 parity comparisons.
- `python3 -m unittest discover -s tools -p 'test_*.py'` — passed, 8 tests.
- `cargo fmt --all -- --check` — passed.
- `cargo clippy --workspace --all-targets -- -D warnings` — passed, no
  warnings.
- `cargo test --workspace` — passed, 3 unit tests; all other crate and doc-test
  targets ran 0 tests.
- `git diff --check` — passed.

Parity count is **0/0 registered fixtures**. The tests establish checker
behavior only; they do not establish Python/Rust implementation parity.
