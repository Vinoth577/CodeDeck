# Golden fixtures

Offline parity fixtures for the Rust core (see `DECISIONS.md` B4/B5):

- `captcha/` — real + synthetic captcha PNGs with a manifest and expected
  answers (Rust must match the Python solver on every entry).
- `parsers/` — problem HTML, partial-response XML and expected parse output.

Fixtures are added during Phase 0; no secrets or session cookies may be
committed here.
