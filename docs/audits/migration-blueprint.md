# Cross-Platform GUI Migration Blueprint — skillrack-cli

> **Status: historical audit artifact.** Kept for background; superseded where
> `DECISIONS.md` or `../design/ui-ux-plan.md` disagree.

**Audited code:** `skillrack/` (~116 Python modules, ~9,700 LOC), `pyproject.toml`, `packaging/skillrack.spec`, `docs/09-platforms.md`, tests (58 files, ~5,400 LOC).
**Targets:** Windows, Linux, macOS, Android, iOS.
**Note:** everything from the previous analysis is recorded here.

---

## 1. Module & Dependency Inventory

### 1.1 Third-party libraries

| Library | Used in | Weight |
|---|---|---|
| `httpx` | session, problems, solver, stats, leaderboards, medals, watch, updater/fetch | Core |
| `Pillow` | `solver/captcha_bitmap.py` (optional import, degrades to `None`) | Core, tiny surface |
| `rich` | `cli/ui.py` (panels, spinner, styled text) | CLI only |
| `InquirerPy` | `cli/prompter.py`, `cli/interactive*.py` (lazy import) | CLI only |
| `keyring` | `credentials/keyring_backend.py` (lazy import) | Core, optional |
| `Playwright` | `watch/worker.py` (optional `watch` extra) | Optional feature |

Stdlib: argparse, pathlib, tempfile, shutil, subprocess, threading, queue, concurrent.futures, xml.etree, html.parser, tarfile, zipfile, hashlib, base64, json, os, sys, time, logging, re, dataclasses, importlib, binascii, io, contextlib, urllib.

### 1.2 Internal modules by category

**(A) UI / CLI I/O**
- `cli/`: `main.py`, `parser.py`, `context.py`, `ui.py`, `prompter.py`, `interactive.py`, `interactive_lists.py`, `interactive_problems.py`, `interactive_shared.py`, `interactive_solve.py`, `captcha_prompt.py`, `problem_show_cmd.py`, all `*_cmds.py` (account, auth, crawl, editor, leaderboard, medals, problems, solution, solved, solver, stats, units, update, watch_mirror), all `*_parser.py`.
- `watch/`: hybrid — interactive mirror UI (screenshots, headed browser).

**(B) Network / Scraping**
- `session/`: `client.py` (httpx factory + cookie persistence), `forms.py`, `login.py`, `flow.py`, `profile.py`, `profile_parse.py`, `resume_parse.py`, `account.py`.
- `problems/`: `api.py`, `nav.py`, `paging.py`, `paging_fetch.py`, `crawl.py`, `crawl_walk.py`, `learn.py`, `learn_harvest.py`, `learn_text.py`, `parsers_lists.py`, `parsers_detail.py`, `solved.py`, `cache.py`.
- `solver/`: `api.py`, `payload.py`, `run.py`, `run_payload.py`, `entry.py`, `captcha_entry.py`, `editor.py`, `editor_parts.py`.
- `stats/`: `code.py`, `mcq.py`, `score.py`; `leaderboards/`: `board.py`; `medals/`: `fetch.py`.
- Shared: `httputil.py`, `partial.py`, `datatable.py`, `htmlutil.py`, `htmltext.py`, `site.py`, `site_actions.py`, `site_mirror.py`, `updater/fetch.py`.

**(C) CPU / Memory-Intensive Algorithms**
- `solver/captcha_bitmap.py` — only real image processing: PNG decode via Pillow, grayscale conversion, threshold LUT, bottom-band crop, bounding-box detection, column-run glyph segmentation, exact bitmap template matching. Pure-Python pixel loops.
- HTML/XML/regex parsing: `htmlutil.py`, `partial.py`, `problems/parsers_*.py`, `stats/*_parse.py`, `leaderboards/parse.py`, `medals/parse.py`, `cli/medals_parser.py`.
- `updater/archive.py` — tar/zip extraction with path-traversal guards.

**(D) OS / Filesystem / Storage**
- `config.py` — platform config roots (%APPDATA%, ~/Library/Application Support, XDG), atomic private JSON writes (mkstemp → fsync → os.replace, 0600/0700).
- `credentials/` — store facade, keyring_backend (Secret Service/Keychain/Credential Locker), file_backend (0600 file).
- `solver/captcha_store.py`, `problems/cache.py`, `version.py`.
- `updater/` (layout, stage, apply, archive, manifest) — versioned install tree, symlink/junction flips, subprocess calls to `cmd`, process exec.
- `watch/browser.py` — browser discovery (Applications dirs, `shutil.which`, Android build.prop check).

---

## 2. Cross-Platform & Mobile Compatibility Audit

### 2.1 Hard blockers on iOS / Android

- `watch/` (Playwright): `sync_playwright().start()`, `launch_persistent_context`, headed Chromium. iOS forbids spawning a desktop browser; Android only works via Termux/proot, not inside an app sandbox.
- `updater/`: `subprocess.run(["cmd", ...])`, `mklink`, symlink/junction flips, chmod, exec of a new binary — app sandboxes cannot self-modify.
- `credentials/keyring_backend.py`: no Secret Service / Credential Locker / Keychain equivalent via the `keyring` package on mobile.
- `config.py`: `%APPDATA%`, `~/Library/Application Support`, XDG paths do not exist in a mobile sandbox; must use the app container.
- `cli/`: argparse, rich, TTY checks, InquirerPy, getpass have no terminal in a GUI app.
- `solver/captcha_entry.py`: human captcha prompt (via `CaptchaPrompt`) must become an in-app image + numeric field dialog.
- `packaging/skillrack.spec`: PyInstaller onedir route is not viable for mobile.

### 2.2 Native-dependency exposure

- **Pillow** is the only native extension in the core path; iOS/Android wheels are not a supported target. Used operations (grayscale, crop, threshold LUT, bbox, getbbox, tobytes) are trivial to reimplement in Rust (`image` + `png` crates) with no feature gap.
- `keyring` uses per-OS backends; route mobile secure storage through iOS Keychain / Android Keystore.
- Playwright bundles a browser binary (desktop only).

### 2.3 Blocking synchronous operations (would freeze a 60 fps UI thread)

- All `httpx.Client` calls (timeout up to 45 s).
- `problems/nav.py`: `time.sleep(0.5 * 2**attempt)` retry backoff (~3.5 s per URL).
- `solver/run.py`: `time.sleep(poll_interval_s)` polling loop (180 s default).
- `watch/facade.py`: worker start timeout 180 s; command futures 300 s.
- `watch/worker.py`: Playwright launch/navigation/screenshot (minutes).
- `cli/prompter.py`: `InquirerPy(...).execute()` blocks until input.
- `solver/captcha_entry.py`: human captcha prompt blocks until input.
- `config.py`: fsync + os.replace retry loop (~250 ms worst case).
- `problems/crawl.py`: sequential page loop (minutes).
- `updater/`: subprocess + file ops (seconds).

Every network, browser, prompt, and polling call must move behind `async`/worker execution before any UI is attached.

### 2.4 Portability-relevant notes

- `USER_AGENT` is pinned to desktop Chrome on X11 (harmless, should be configurable).
- `sys.stdin.isatty()` gates interactive mode; a GUI has no TTY.
- `tempfile.NamedTemporaryFile` + `os.replace` semantics differ under iOS data protection; use the app container.
- `threading` in `watch/facade.py` isolates Playwright's event loop from InquirerPy; disappears with the watch redesign.
- Android already has explicit handling (`watch/browser.py` checks `/system/build.prop`; keyring silently unavailable → file fallback; watch unsupported with clear warning).

---

## 3. Architecture & Library Mapping

### 3.1 Flutter + Rust (`flutter_rust_bridge`) vs Tauri v2 (Web UI + Rust)

| Criterion | Flutter + Rust | Tauri v2 |
|---|---|---|
| Five-platform coverage | First-class all five | Desktop strong; mobile supported since 2.0 but young |
| UI fit (forms, tables, text, code editor) | Excellent widgets; code editor via `re_editor`/CodeMirror | Excellent: reuse Ace/Monaco/CodeMirror directly |
| FFI/IPC | `flutter_rust_bridge`: generated bindings, async, `Stream` support | `tauri::command` + `invoke`, events/channels; mobile commands work |
| Rendering | Native (60/120 fps) | WebView rendering |
| Reuse of current Python logic | Requires Rust port either way | Requires Rust port either way |
| Risk on mobile | WebView-independent | WebView-dependent, mobile maturity youngest |

**Recommendation: Flutter + Rust (`flutter_rust_bridge`)** as primary architecture: the app is mobile-inclusive, text/forms-heavy, needs long-running background work with progress streams, and FRB is the most mature async/stream bridge across all five targets. Use Tauri v2 only for a desktop-first variant.

### 3.2 Rust crate replacements

| Python dependency / role | Rust replacement | Notes / gaps |
|---|---|---|
| `httpx` client, cookies, redirects | `reqwest` + `cookie_store` (`reqwest_cookie_store`) | Use `rustls-tls` to avoid OpenSSL cross-compilation on mobile |
| async runtime / retry | `tokio`, `tower`, hand-rolled backoff (reproduce `nav.py` GET-only retry) | |
| `html.parser` custom DOM | `scraper` (html5ever) | Closest to the current node-walk API |
| `xml.etree` partial responses | `quick-xml` | Must handle malformed fragments |
| regex parsing | `regex` | Same patterns |
| JSON config/cache | `serde` + `serde_json` | |
| `Pillow` bitmap ops | `image` (png feature) | Reimplement grayscale, threshold LUT, bbox, column runs; no feature gap |
| `tempfile` / atomic writes | `tempfile`, `atomic-write-file` | |
| `keyring` | desktop: `keyring` crate; mobile: iOS Keychain / Android Keystore | **Gap:** no single crate covers mobile; route through Flutter secure storage |
| config dirs | `directories` (desktop); mobile container paths from `path_provider` | |
| updater / subprocess | Drop on mobile; `self_update` (desktop only) | Store-managed updates on iOS/Android |
| Playwright (`watch/`) | Optional desktop: `headless_chrome` (CDP) or `fantoccini`; replace with in-app WebView on mobile | **Gap:** no mobile equivalent |
| archive | `tar`, `flate2`, `zip` | |
| hashing | `sha2` | |
| parallelism | `rayon` (CPU: captcha segmentation, parsing batches), `tokio` (I/O) | |
| errors/logging | `thiserror`, `tracing` | |
| progress streams | `tokio::sync::mpsc` → FRB `StreamSink` | |

### 3.3 FFI / IPC boundary (minimal contract)

Rust side (opaque to the UI):
```
struct Account / Credentials
struct ProblemSummary / ProblemDetail / EditorState / CaptchaChallenge
struct RunProgress / RunResult / CrawlProgress
struct ProfileInfo / LeaderboardRow / MedalRow / StatsRow
struct WatchEvent
```
UI never sees cookies, `ViewState`, form field IDs, or file paths; opaque tokens (`editor_token`, `challenge_token`) carry JSF state inside the Rust core.

Async commands the UI calls:
```
login(credentials) -> Account
logout() -> ()
status() -> Account?
list_levels() -> Vec<Level>
list_categories(level) -> Vec<Category>
list_tracks(level, category) -> Vec<Track>
list_sets(level, category, track) -> Vec<Set>
list_problems(...) -> Page<ProblemSummary>
get_problem(...) -> ProblemDetail
open_editor(...) -> EditorState | CaptchaRequired(CaptchaChallenge)
submit_captcha(challenge_token, answer) -> EditorState
run_solution(editor_token, code?, blanks?, language?, custom?) -> stream RunProgress
solve_problem(...) -> RunResult
crawl_catalogue(levels, opts) -> stream CrawlProgress
fetch_solved(kind) -> Vec<SolvedRow>
leaderboard(board, page) -> Page<LeaderboardRow>
medals(opts) -> Vec<MedalRow>
mcq_reports() / mcq_detail(i) / code_reports() / code_summary(i)
score_analysis() / time_questions(mins, secs, recent)
ensure_session() -> Account?
```

---

## 4. Phased Migration Plan

**Phase 0 — Baseline & contract capture (1–2 wks):** record HTML/partial-response fixtures and HTTP cassettes for every flow (list → detail → captcha → editor → run/poll → stats/leaderboards/medals); freeze the `site.Skillrack` public surface as the migration contract; add cross-platform CI. *Exit test:* cassettes replay deterministically through the current Python client.

**Phase 1 — Decouple CLI from core (2–3 wks):** split into `skillrack-core` (session, problems, solver, stats, leaderboards, medals, credentials, config) and `skillrack-cli` (argparse, rich, InquirerPy, interactive menus); remove CLI imports from the core; inject progress callbacks, prompt callables, clock/sleep, and credential-store interfaces. *Exit test:* core imports with no CLI dependency; all tests pass; CLI behavior unchanged.

**Phase 2 — Port pure algorithms to Rust (3–4 wks):** create the Rust core crate with `models`, `html` (DOM + text), `partial` (Quick-XML), `datatable`, `captcha` (PNG → glyph segmentation → template match), `parsers` (lists/detail/stats/leaderboards/medals). Port the captcha decoder first (only CPU-heavy algorithm, exact observable behavior). Golden tests: Rust outputs must match Python outputs on every recorded fixture. *Exit test:* `cargo test` green on all host OSes.

**Phase 3 — Port the network/session core (4–6 wks):** `reqwest` client with cookie-store persistence, JSF form engine, ViewState rotation, retry/backoff, auth-expiry detection, paginator Ajax payloads. Port login/session/profile, navigation/paging/crawl, solver payload/run/poll, stats, leaderboards, medals, updater download (desktop only). Test against cassettes with wiremock plus failure paths (stale view, expired session, captcha error, retryable status). *Exit test:* a Rust CLI harness reproduces every read-only flow on cassettes and one live smoke run.

**Phase 4 — FFI bridge (2–3 wks):** add `flutter_rust_bridge`, generate bindings, implement the Section 3.3 contract with opaque tokens and `StreamSink` progress. Contract tests from Dart: open editor → captcha fallback → run stream → result. *Exit test:* a minimal Flutter shell performs login, browse, and a custom-test run end to end.

**Phase 5 — GUI application (6–10 wks):** responsive shell (drawer desktop / bottom tabs mobile); screens: Login/Status, Problem browser (level → category → track → set → list), Problem detail, Editor (free-code + fill-in-blanks), Captcha dialog (image + numeric), Run progress, Stats, Leaderboards, Medals, Profile. Code editor via `re_editor` or Ace/Monaco. Platform services: secure storage (Keychain/Keystore), app-container paths, share/export captcha images. Remove/disable the watch mirror on mobile; reimplement as an embedded WebView with cookie injection if retained on desktop.

**Phase 6 — Platform packaging & release (3–4 wks):** Windows MSIX, macOS notarized app, Linux AppImage/Flatpak/deb, Android AAB, iOS IPA; replace self-update with store updates on mobile and an optional signed updater on desktop; signing, CI artifacts, device checklists.

**Phase 7 — Decommission or retain the CLI:** keep the Python CLI as a headless companion for Termux/CI, or retire it once parity is proven; `docs/` fixtures stay as the regression corpus.

---

### Executive summary

97% of the code is HTTP + HTML/XML parsing + small dataclasses; exactly one native-dependency hotspot (`Pillow` in a ~180-line captcha decoder) and one truly non-portable feature (`watch/` Playwright). Recommended path: a Rust core that mirrors the existing `site.Skillrack` facade, a thin FFI contract with opaque JSF state and progress streams, and a Flutter UI over `flutter_rust_bridge`; Tauri v2 is the fallback for a desktop-first variant. Biggest risks: JSF `ViewState` fidelity in the Rust port, and the mobile credential/update story — contained by the Phase 0 cassette corpus and the Phase 1 interface split.
