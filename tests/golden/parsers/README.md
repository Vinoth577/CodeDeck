# Parser golden fixtures

M2 contains 53 records for the shared HTML tree/text helpers and partial
response helpers. Six trimmed offline markup fixtures were extracted from the
reference CLI's `fixtures_pages.py` and `fixtures_detail.py`; edge fixtures
cover entity decoding, malformed nesting, XML errors, and poll-ID variants.
No live site data, credentials, profile fixtures, watch/browser material, or
session state is included.

Each record has C9's `id`, `input`, and `expected` fields plus the required M2
`operation` and optional `options` from decision C11. Inputs are relative to
this directory. Expected values are frozen outputs from the local Python
reference implementation.

Run `tools/parsers_python_results.py` and the `parser_results` Rust example,
then compare the JSONL files with `tools/parity.py`. The M2 exit gate is exact
agreement for every record, including malformed XML errors and fallbacks.
