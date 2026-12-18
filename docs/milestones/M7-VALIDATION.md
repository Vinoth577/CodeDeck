# M7 — Product API and FFI boundary

Updated: 2026-12-18

## Contract

M7 follows `DECISIONS.md` C16 and `../design/ui-ux-plan.md` §7. The opaque,
cloneable `ProductApi` owns the loaded content snapshot, JSON user state, and
job registry. Its synchronous API covers search and corpus lookup; attempts,
bookmarks, notes, drafts, site status, settings, and streaks; plus job listing,
status, cancellation, and event subscription. `ApiError` crosses the future
FFI boundary with stable typed codes and generic messages. Errors do not expose
paths, serialized state, captcha bytes, or lower-level HTTP details.

`solve_captcha_at_path(String)` reads the image inside Rust and returns only
`Option<u32>`; read errors use a generic `CaptchaInput` error. Invalid image
content abstains with `None`. No generated bridge code or Flutter files are
part of M7. The credential store's host callback remains a trait contract.

## Public API

- `ProductApi`, `ApiError`, `ApiErrorCode`
- `solve_captcha_at_path`

Exports are from `codedeck_runtime`; implementation is in
`crates/runtime/src/api.rs`.

## Verification

The API integration test composes bundled content and local JSON state, then
searches a problem, reads its statement and solutions, records an attempt,
updates bookmark/note/site status, and checks the streak. Additional tests check
path-only captcha behavior and that state errors do not reveal local paths or
stored bytes. Full test totals are recorded in `M8-VALIDATION.md`.

No live site access, account operation, or submission was performed.

## Deferred

- `flutter_rust_bridge` bindings and Dart host adapters remain future work.
- The exposed job registry supports observing/cancelling jobs; product run,
  crawl, and sync job implementations remain outside this milestone.
- M7 tests are offline and do not validate platform-specific bridge generation.
