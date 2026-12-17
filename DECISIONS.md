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
