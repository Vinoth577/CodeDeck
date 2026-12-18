# M4 — Corpus and search validation

Updated: 2026-12-18

## Scope and source audit

M4 implements the offline content plane from `DECISIONS.md` C13 and
`../design/ui-ux-plan.md` §7. The local `skillrack-solutions` checkout at source commit
`adaf6b6bc099a475ff07a6f95c912d3bbd5a9caf` contains 938 Markdown statements
and 1,238 solution files. The statements split into 582 numeric `program_id`
records and 356 Level-1 Learn units without editor IDs. Trust metadata counts:
100 `site-viewed`, 356 `solved-inspected`, 481 `unsolved-authored`, and 1
`verified-recorded`. Every statement has at least one matching solution.

The reference `scripts/query_problems.py` selects RapidFuzz when installed and
falls back to `difflib.SequenceMatcher`. M4's frozen baseline deliberately
forces the difflib path. No reference or live site files are modified.

## Deliverables

- `codedeck-core::content`: typed frontmatter, `CorpusId`, `SolutionTrust`,
  separate `SiteStatus`, `ProblemSummary`, paging/facets, bundled corpus load,
  statement/solution lookup, and deterministic search.
- Search order: normalized exact title, title prefix, title-token match,
  statement substring, then edit-distance fallback. Numeric IDs sort before
  slug IDs for equal scores. Unknown user site state is the default.
- `assets/corpus/bundle.json`: offline corpus snapshot with source commit,
  938 statements, and 1,238 solution files.
- `tools/build_corpus_bundle.py`: deterministic local bundle generator with
  corpus-size, ID-split, Learn-unit, and trust-label checks.
- `codedeck-runtime::ContentStore`: bundled fallback, immutable snapshots,
  commit-pinned remote manifest/archive validation (SHA-256), bounded safe
  tar.gz extraction, corpus validation before activation, and versioned active
  pointers retaining older snapshots. Loopback tests cover successful refresh,
  hash-mismatch rollback, and fallback after the newest local snapshot is
  corrupted.
- 12 search queries under `tests/golden/search/`; baseline expectations are
  frozen from Python difflib. `expected_rust` plus a required review reason
  records intentional scorer differences.

## Refresh contract and current limitation

`RefreshConfig` takes a latest-commit API URL and a manifest URL template with
`{sha}`. The latest endpoint may return a GitHub commit object or the GitHub
commits API array. The commit-pinned JSON manifest is:

```json
{
  "schema_version": 1,
  "commit_sha": "<40-hex-commit>",
  "archive_url": "https://…",
  "archive_sha256": "<64-hex-sha256>"
}
```

The manifest must be hosted at a commit-pinned URL. The archive must contain
`statements/` and optionally `solutions/` beneath a repository root. Only
regular UTF-8 content files are accepted. URL checks permit HTTPS, with HTTP
allowed only for loopback tests. The currently inspected upstream checkout has
no snapshot manifest, so an actual refresh cannot succeed until the source
publishes this small manifest. Bundled offline content remains available.
No live request was made.

## Search parity evidence

Frozen corpus queries: 12. Python output matched the frozen baseline 12/12;
Rust output matched its reviewed expected ranking 12/12. Strict full top-10
ranking parity is 0/12, and top-1 agreement is 8/12. All 12 Rust rankings
currently carry a per-query review note because the tiered scorer and the
reference's full-text difflib scores produce different ordering. This is
recorded rather than presented as exact parity. A later scorer change should
review these fixtures and update C13 before changing the contract.

## Verification commands

Run from the repository root, fully offline:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace  # loopback-only tests need local listener permission
python3 tools/parity.py audit
python3 -m unittest discover -s tools -p 'test_*.py' -v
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

The parity checker is standard-library-only. Search output generation imports
the local reference implementation and reads the checked-in corpus/query
fixtures; neither runner contacts the SkillRack site.

## Gaps

- Upstream must publish the commit-pinned snapshot manifest before HTTPS refresh
  can be exercised against a real release.
- The 12 query set is small and has four top-1 disagreements; exact ranking
  equivalence is not claimed.
- At M4, site solved/attempted state was absent and entries were unknown. M5
  now supplies the separate local status overlay; the corpus still never infers
  site state from solution trust labels.
