# Golden fixtures

Offline parity fixtures for the Rust core, governed by `DECISIONS.md` B5, C4,
C9–C13. M0 established the manifest skeleton; M1 populates the privacy-reviewed
captcha corpus; M2 adds shared parser fixtures; M4 adds search rankings.

- `captcha/manifest.json` — sanitized real or synthetic PNG input paths and
  expected values (125 registered cases).
- `parsers/manifest.json` — offline HTML/XML inputs, operation names, and
  expected JSON outputs from the reference CLI (53 registered cases).
- `search/manifest.json` — frozen top-10 rankings for the `difflib` reference
  fuzzy-query baseline.

Each manifest uses schema version `1` and has a `fixtures` array. A record has
`id` (unique within the manifest), `input` (relative path under its fixture
area), and `expected` (a JSON value). Parser records also have an `operation`
and optional `options`. Search records store a query request and a Python
`expected` ranking; reviewed Rust differences use `expected_rust` and a
`review_reason`. See the milestone validation docs for details. Validate manifests
and compare Python/Rust JSONL results with `python3 tools/parity.py` from the
repository root. The checker is offline and uses only Python's standard library.

Do not add credentials, cookies, account metadata, unreviewed captcha images,
or the source corpus' `labels.tsv` / `meta.tsv`. Captcha images must be checked
for account-ID noise and sanitized before they are committed.
