# CodeDeck — Decisions Log (authoritative resolutions)

> **Status: authoritative.** This file wins over every other document in this
> folder when they disagree.

Resolves the conflicts found in the plan audit (A1–A5). When a document disagrees
with this file, **this file wins** until the older document is updated.

| # | Conflict | Resolution | Status |
|---|---|---|---|
| A1 | Watch/Playwright fate | **Deleted from scope entirely.** No watch mirror, no WebView reimplementation, on any platform. `skillrack/watch/` is not ported. `migration-blueprint.md` Phase 5 ("reimplement as embedded WebView if retained") and the red-team "desktop-only CLI feature" framing are **superseded**. | Decided |
| A2 | Phase numbering | Roadmap is **Phase 0–6** (red-team numbering), plus **Phase 7 (optional, post-app)**: decommission or retain the Python CLI as a headless companion. Phase 7 is not part of the app milestones and has no exit gate until the app reaches parity. | Decided |
| A3 | "Background jobs" wording | Jobs are **in-app non-blocking**: they keep running while the app is in the foreground and the user navigates between screens. They are **not** OS-level background execution — iOS/Android may suspend the app and pause jobs (red-team §1.5). UI must never claim otherwise. | Decided |
| A4 | Storage choice | **JSON now → `redb`** (embedded, pure Rust) for corpus index, attempts, bookmarks, notes, streaks, settings. **SQLite is not used**; keeps the no-NDK gate. Revisit only with an explicit new decision. | Decided |
| A5 | Architecture naming | The monorepo layout is canonical and lives in `ui-ux-plan.md` §7.1: `crates/{core,http,parsers,captcha,crawl,runtime}`, `ui/` (Flutter), `ffig/`, `tests/golden/`, `tools/`. | Decided |

## Consequences recorded

- No mobile gating is needed for watch (it no longer exists). Playwright disappears
  from every dependency list and build target.
- Capture streams (`RunEvent`, `CrawlEvent`, `SyncEvent`, `JobEvent`) remain the only
  long-running mechanism; cancellation tokens are mandatory.
- Corpus sync and crawl schedulers must be written so a suspended app resumes
  cleanly (jobs are resumable/restartable, not assumed to keep running).

---

# Section B resolutions (gaps)

Explained in conversation; recorded here. Same rule: this file wins.

| # | Gap | Resolution | Status |
|---|---|---|---|
| B1 | `git pull` on mobile | **Bundle a known-good corpus + HTTPS tarball refresh** of `main`: check commit SHA (GitHub API), download only on change, `sha2` verify, atomic swap, keep last good copy. No git binary; same path all platforms. `gix` only if incremental size ever matters. | Decided |
| B2 | `program_id` coverage (582/938) | 582 with ID → direct site/editor. The 356 `null` are **Level-1 Learn units** (all have `chapter_title`; `learn.py:118`) → statement + solution + "Open Learn page" (`lev1.xhtml`), **no editor/run**. Cache discovered IDs in a local override table; title-match only with user confirmation. | Decided |
| B3 | Solution trust levels | Define the 4 statuses in-app; Solutions tab sorts verified first (`verified-recorded` > `solved-inspected` > `site-viewed` > `unsolved-authored`); authored collapsed as "unverified", never auto-run; local-only "verified by you" upgrade after a passing run; per-solution status in the index. | Decided |
| B4 | Search semantics | **Defined Rust scorer** (normalize → title exact/prefix/token → statement substring → edit-distance fallback; `nucleo-matcher`/`strsim`), validated against **frozen golden queries** captured from `query_problems.py` now (rapidfuzz absent ⇒ difflib baseline). Top-N parity or reviewed deviation; deterministic tie-break. | Decided |
| B5 | Captcha golden corpus | Phase 0 builds it: the 2 embedded real samples + **harvested real captchas** (Python solver as oracle; keep only decoded) + synthetic glyph combos. Gate: Rust == Python on every sample and identical abstain on corrupted ones; corpus in `tests/golden/captcha/` with manifest. | Decided |
| B6 | Mobile credentials | `CredentialStore` trait: desktop → existing keyring/file; mobile → **`flutter_secure_storage`** (Keychain/Keystore). Protect the cookie jar too. Part of §7 contract and Settings spec. | Decided |
| B7 | Notifications | `flutter_local_notifications` + `timezone`: permission only on enable; daily reminder in local tz; local "streak at risk" evening nudge; ≤2 recurring notifications; tap deep-links to Home/Today. | Decided |
| B8 | Rate limiting | One global live-HTTP queue: 1 req/s burst 2, existing exponential backoff, in-flight dedupe, 200–300 ms search debounce, ~5 min stale-while-revalidate TTL. | Decided |
| B9 | Offline solved status | Local table of **the user's site state** (solved/attempted/unknown) from a post-login catalogue sync; `unknown` shows neutral `○` and filters as not solved. **Corpus status is never shown as the user's status.** | Decided |
| B10 | Scope ambiguity | Resolved by the user: "drop watch/browser for all" — watch/browser is dropped on **every** platform; the **5 targets** (Windows, Linux, macOS, Android, iOS) remain in scope. | Decided |

---

# Section C — Backend-first milestone plan (M0–M8)

The user approved a backend-first execution breakdown. **A2 still defines the
official roadmap (Phase 0–6 + optional Phase 7)**; M0–M8 are the working
milestone breakdown inside those phases, not a replacement numbering.

| Milestone | Goal | Maps to phase | Scope decisions |
|---|---|---|---|
| M0 | Baseline audit + golden/parity harness | Phase 0 | Audit current workspace + reference repos; create `tests/golden/` and `tools/` harness; report contract before M1. |
| M1 | Captcha core + golden corpus | Phase 2 | Use the **local 120-sample labelled corpus** (`skillrack-cli/lab/corpus`, 120/120 with Python oracle) + 2 embedded samples + synthetic cases. **No live harvesting required initially.** Check/sanitize PNG line-1 account-ID noise before committing any real captcha image; do not commit `labels.tsv` user metadata or secrets. Gate: same answer as Python on every sample + identical abstain on corrupted inputs. |
| M2 | Parsers core | Phase 2 | Port custom HTML/text/partial-XML/regex extractors (keep `htmlutil.py` behavior; do not substitute html5ever normalization). Extract real-markup fixtures from `skillrack-cli/tests/fixtures_*.py` into `tests/golden/parsers/` — no live scrape needed. |
| M3 | HTTP + JSF execution core | Phase 3 | `reqwest` with `rustls-tls`, cookie-store trait, ViewState/form engine, paginator Ajax payloads, retry/backoff, global rate-limit queue (B8), cancellation (A3). Tests use mock server/cassettes; live probes only after approval. **Real runs can mark problems solved on the site — never run live without explicit approval.** |
| M4 | Corpus/content plane | Phase 2–3 product layer | Frontmatter parser; 582-with-ID vs 356 Learn units (B2); solution statuses (B3); defined Rust search scorer + frozen golden queries from the current difflib baseline (B4); bundled corpus + HTTPS tarball refresh/verify/atomic swap (B1). Implement to the §7 Product API contract. |
| M5 | Local state/storage + product models | Phase 2–3 product layer | Attempts, bookmarks, notes, drafts, streaks, settings in a pure-Rust JSON store now with a redb-ready abstraction (A4); user site-state table separated from corpus status (B9). Rust core owns storage; no SQLite. |
| M6 | Runtime/jobs + credential/session abstraction | Phase 3 | Tokio runtime, cancellation tokens, event streams (`RunEvent`, `CrawlEvent`, `SyncEvent`, `JobEvent`), job registry; in-app non-blocking jobs only (A3). Credential/session boundary per **C1** below. |
| M7 | Core integration API/FFI boundary | Phase 4 | Expose Product API with typed structs/opaque handles/typed errors for later `flutter_rust_bridge` generation; captcha crosses FFI by path only; end-to-end offline tests. Do not generate/touch UI bindings without approval. |
| M8 | Packaging readiness / cross-platform checks | Phase 6 readiness gate | Dependency/platform-gating checks (no subprocess/symlink/OpenSSL/native-tls/Pillow/SQLite/watch in mobile paths), Linux/desktop build checks, document remaining CI/OS toolchain work. **Not full packaging/signing** (that remains Phase 6). |

## Section C decisions & clarifications

| # | Item | Resolution | Status |
|---|---|---|---|
| C1 | B6 mobile credential boundary | Rust defines `CredentialStore` + desktop implementations; on mobile secure persistence is supplied by Dart via `flutter_secure_storage` (iOS Keychain / Android Keystore) across the FFI/Dart boundary, since Flutter plugins cannot be called directly from Rust. The session cookie jar is protected the same way. Exact adapter shape is contracted at M6. | Decided (shape at M6) |
| C2 | Reference Python Phase 1 decoupling | Not a CodeDeck task: the Python CLI is kept read-only as reference/oracle; the Rust core is built fresh. The old Phase 1 CLI/core split is N/A. | Decided |
| C3 | UI freeze | During M0–M8, do not modify `ui/` except where strictly required to keep the project compiling. UI work resumes only after explicit user approval. Existing Flutter baseline tests stay green. | Decided |
| C4 | M1 captcha corpus privacy | Real PNG line 1 may contain account-ID noise (`<roll>@vec`); inspect/sanitize before committing images; never commit session material or account metadata. Prefer synthetic + privacy-safe samples if real images contain identifiers. | Decided |
| C5 | M2 fixture source | Reference fixtures are inline Python markup strings in `skillrack-cli/tests/fixtures_*.py`; extract them into golden files rather than live-scraping. Exclude watch/browser fixtures/tests. | Decided |
| C6 | M8 host limitation | Current host is Linux; cross-platform dependency/config checks run here, while iOS/macOS/Windows/mobile builds require CI or matching toolchains and are documented as remaining work. | Decided |
| C7 | Real run mutation | A real (non-custom) site run can mark a problem solved; treat `run` as mutating. M3 stays on mock/cassette tests until explicit live approval. | Decided |
| C8 | Product API canonical names | `ui-ux-plan.md` §7 is the naming/type contract for M4–M7; deviations require a decision recorded here. | Decided |
