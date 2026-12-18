# M6 — Runtime jobs and credential/session boundary

Updated: 2026-12-18

## Contract

M6 follows `DECISIONS.md` C15, `../design/ui-ux-plan.md` §7, and A3/B6. Jobs are
in-process Tokio tasks. `JobRegistry` exposes queued/running/terminal snapshots
and a bounded broadcast stream with per-job sequence numbers. Tasks receive a
`CancellationToken`; cancellation is cooperative for 250 ms, then the task is
aborted. Panics become a non-sensitive `Internal` failure. Consumers can
recover a missed/lagged event by querying job status. Terminal records stay in
memory until `forget` is called. No OS background execution, persistence across
restart, or automatic restart is claimed.

Typed `RunEvent`, `CrawlEvent`, `SyncEvent`, and `JobEventKind` payloads are
defined for later product integration; this milestone does not implement site
login, run submission, catalog crawling, or corpus synchronization jobs.

`CredentialStore` accepts account/purpose keys for passwords and opaque session
cookie-jar snapshots. `CredentialSecret` zeroizes on drop and redacts its
`Debug` output. The desktop `PrivateFileCredentialStore` writes separate
versioned credential JSON atomically; Unix files are created with mode `0600`
and broader existing permissions are rejected. Windows relies on the host
placing the file under a current-user app-private config directory. The file is
plaintext protected by those OS permissions; an OS keyring adapter can replace
it later. The file backend is compiled only for Linux, macOS, and Windows.
Mobile uses the `CredentialStore` host boundary for Dart secure storage and has
no Rust file/keyring credential backend. M7 will wire that boundary through
FFI. M5 user-state JSON and credential JSON remain separate.

## Public API

- Jobs: `JobRegistry`, `JobContext`, `JobId`, `JobKind`, `JobStatus`,
  `JobSnapshot`, `JobEvent`, `JobEventKind`, `JobFailure`, and typed Run/Crawl/
  Sync payloads under `codedeck_runtime`.
- Credentials: `CredentialStore`, `CredentialKey`, `CredentialPurpose`,
  `CredentialSecret`, `CredentialError`, and desktop-only
  `PrivateFileCredentialStore` under `codedeck_runtime`.
- Dependency: pure-Rust `zeroize` for secret values.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Tests cover ordered job events, typed failure, panic handling, cancellation
cleanup, forgetting completed work, secret redaction, separate password/cookie
keys, private Unix file permissions, malformed/newer credential files, and
the existing corpus/state/HTTP suites. M3/M4 loopback tests need local listener
permission. No live SkillRack request or submission was made.

## Gaps

- The private-file backend stores secrets as plaintext under OS file
  permissions; an OS keyring adapter is not implemented in this offline M6
  slice.
- The opaque cookie-jar credential slot is ready, but M3's in-memory reqwest
  jar is not serialized into it yet. Session login/restore integration is later
  work.
- Mobile credential access needs the M7 FFI host adapter.
- Job event subscribers can lag the bounded channel; status snapshots recover
  current state, while intermediate output events are not replayed.
- Active jobs are not recoverable after process termination. Higher-level
  operations need resumable checkpoints before they can claim restart behavior.
