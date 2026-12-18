# Red-Team Review — Migration Plan vs `skillrack-cli`

> **Status: historical audit artifact.** Kept for background; superseded where
> `DECISIONS.md` or `../design/ui-ux-plan.md` disagree.

Scope: the migration blueprint previously recorded in `migration-blueprint.md`, audited against the actual code in `skillrack/`, `pyproject.toml`, `uv.lock`, `packaging/skillrack.spec`.

Method: every finding cites the exact file/function. Read-only audit; nothing was modified in the repo.

---

## 1. Mobile OS & App Store Traps

### 1.1 Playwright / watch — hard blocker on iOS and Android

- Evidence: `skillrack/watch/worker.py:42` imports `playwright.sync_api`, `skillrack/watch/worker.py:66` calls `launch_persistent_context(...)`. `skillrack/watch/browser.py:12` special-cases Android, `:52` searches `/Applications`, `:73` uses `shutil.which`.
- iOS forbids an app from spawning an external desktop Chromium process; Android app sandboxes cannot install Playwright's browser. The existing "headless" mode does not help.
- Consequence: the watch feature **cannot ship on iOS/Android at all**. The blueprint's "keep watch as desktop-only" is correct in direction but must be an explicit platform gate in the UI (the menu must not even render it on mobile) and the underlying Python `watch/` package must be excluded from the mobile Rust core.

### 1.2 Updater — hard blocker on iOS/Android

- Evidence: `skillrack/updater/layout.py:103-111` shells out to `cmd /c rmdir` and `cmd /c mklink /J`; `skillrack/updater/layout.py:130` creates a symlink (`tmp.symlink_to(...)`); `skillrack/updater/stage.py:53` `subprocess.run([exe, "--version"])` (exec of a child process is forbidden on iOS); `skillrack/updater/layout.py:106` chmod on the staged binary; `skillrack/updater/layout.py:80` `os.readlink`.
- Consequence: the whole "verify SHA-256 → stage → smoke-test → flip symlink" pipeline is desktop-only. iOS/Android require store-managed updates (App Store / Play Store). The blueprint must state: **updater is desktop-only, feature-gated; mobile targets get no updater code path**.

### 1.3 Config / cookie / credential paths assume desktop directories

- Evidence: `skillrack/config.py:31-47` picks `%APPDATA%`, `~/Library/Application Support`, or XDG; `skillrack/config.py:102` `tempfile.mkstemp(dir=...)`; `skillrack/config.py:112` `os.replace` with retry; `skillrack/session/client.py:55` writes `cookies.json` via `write_json_private`.
- iOS/Android sandboxes expose no `%APPDATA%`/XDG/`~/Library` and forbid writing to the process cwd.
- Consequence: on mobile, cookie persistence and config writes fail unless a path provider is injected. Also `skillrack/solver/captcha_store.py:default_dir()` falls back to relative `"captcha-shots/"` written to cwd — forbidden on iOS/Android.
- Required action: inject a `PathProvider` (Flutter `path_provider` / app container on mobile; keep the existing `SKILLRACK_CONFIG_DIR` override for desktop).

### 1.4 Keyring unavailable; file fallback stores a plaintext password

- Evidence: `skillrack/credentials/keyring_backend.py:12-16` lazily imports `keyring` and discovers backends (Secret Service / Keychain / Credential Locker); `skillrack/credentials/file_backend.py` stores `{"version":1,"accounts":{...}}` with mode 0600.
- Consequence: on mobile there is no `keyring` backend; the file fallback would place passwords in plaintext JSON inside the app container. Apple/Google store policies make this a poor pattern; the correct mobile equivalents are the iOS Keychain and Android Keystore via Flutter plugins.
- Required action: route credential storage through platform secure-storage plugins on mobile; keep the file backend desktop-only (or behind the existing `SKILLRACK_CREDENTIAL_STORE=file` escape hatch).

### 1.5 Background execution limits

- Evidence: the core has no background-task primitive. `skillrack/solver/run.py:101` uses `time.sleep` (poll interval, default 5 s, timeout 180 s); `skillrack/problems/nav.py:47-54` sleeps in retry backoff; crawler (`skillrack/problems/crawl.py`) is a sequential loop with an `on_progress` callback and `max_sets`/`max_problems` caps.
- iOS suspends background fetch after ~a few minutes; the 180 s solve poll and unbounded crawl cannot be "background" tasks.
- Required action: keep solve/crawl flows **foreground** (user-visible run with progress stream); provide cancellation tokens; do not claim background-execution support.

### 1.6 TLS fingerprinting / raw sockets

- Evidence: no `socket`, no TLS-fingerprinting, no curl-impersonation anywhere in `skillrack/` (grep clean).
- The fixed desktop Chrome `User-Agent` (`skillrack/session/client.py`) is the only evasion; the plan must not claim TLS fingerprinting support.

---

## 2. FFI / Serialization Bottlenecks

### 2.1 Captcha PNG bytes are passed through the boundary as raw `bytes`

- Evidence: `skillrack/solver/captcha_entry.py` sets `png=detail.captcha_png or b""`; `skillrack/solver/captcha_store.py` already writes every fallback PNG to disk (`save_captcha_out` / `save_captcha_image`).
- PNGs are 350x50 two-color images — a few KB each.
- Flutter Rust Bridge marshals `Vec<u8>` into a Dart `Uint8List` (a copy). For per-problem captchas this is tolerable, but the better contract is: **the Rust core persists the PNG into the app container and the UI receives only a file path** (`CaptchaChallenge { file_path: String }`), matching the existing `--captcha-out` / `--captcha-dir` behavior.
- Required action: never put captcha PNG bytes in the FFI contract; use a path.

### 2.2 The crawl catalogue is built entirely in memory and returned as one nested dict

- Evidence: `skillrack/problems/crawl_walk.py` accumulates `track_row["sets"]`, `rows.append(_problem_row(problem))`, etc.; `skillrack/problems/crawl.py` caps via `max_sets`/`max_problems` but the default is unbounded; `skillrack/problems/cache.py:MAX_BYTES = 4_000_000`.
- Consequence: one FFI call returning the whole catalogue would copy a potentially large blob (the blueprint's "crawl → stream CrawlProgress" idea is right, but the revised contract must emit **incremental events** (per level/category/track/set with running counts) and must not materialize the full dict in the UI.
- Required action: `CrawlEvent` stream; list APIs return paged cursors (`ListPage { items, next_cursor }`).

### 2.3 Editor / ViewState / form data travel as `dict[str, str]`

- Evidence: `skillrack/solver/editor.py` `parse_editor` returns an `Editor` dataclass with `form_fields: dict`, `view_state: str`, button ids, execute/render expressions; `skillrack/solver/payload.py` `form_values(editor, overrides)`.
- Consequence: dict marshalling across FFI is slow and opaque. Required action: typed structs (see §5.3 data contracts).

### 2.4 Blocking operations inside the core would freeze the UI thread

- Evidence: `skillrack/solver/run.py:101` `sleep: Callable[[float], None] = time.sleep` with poll interval 5 s and timeout 180 s; `skillrack/problems/nav.py:47-54` retry `time.sleep(0.5 * 2**attempt)`; `skillrack/config.py:96-101` `_replace` retry loop with `time.sleep(0.05)`.
- Consequence: any of these run on the UI thread freeze the frame. Required action: the Rust core must run retries/polls on tokio timers and expose progress via a stream; the injected `sleep` hook must become an async sleep (tokio `sleep`) with a cancellation token.

### 2.5 Mutable shared state (Editor, ViewState) needs opaque handles

- Evidence: `skillrack/solver/run.py` mutates `editor.view_state` across partial responses; `Editor` holds many derived fields.
- Consequence: passing the `Editor` struct by value across FFI creates lifetime/borrow hazards.
- Required action: token-based handles (`EditorToken`, `ChallengeToken`) resolved inside the Rust core, as the blueprint already sketched.

---

## 3. Algorithmic Parity Risks

### 3.1 Captcha bitmap port — the highest-risk parity item

Exact Python pipeline (`skillrack/solver/captcha_bitmap.py`):
1. `Image.open(BytesIO(png))` (any PNG mode: RGB, RGBA, palette, 16-bit).
2. `image.convert("L")` — Pillow uses luma coefficients `0.299/0.587/0.114` with integer rounding.
3. `gray.crop((0, int(height * 0.45), width, height))` — bottom 55 % band.
4. `band.point(_LUT)` with `_LUT = [0] * 128 + [255] * 128` — threshold at 128.
5. `getbbox()` → ink bounding box; crop to bbox; `tobytes()` → row bytes.
6. Column runs of ink; glyph bitmaps matched by **exact byte equality** against embedded templates; unknown glyph/layout → `None` (caller falls back to manual prompt).
7. Expression regex `(\d+)\+(\d+)` + `fullmatch` on the text minus `=`.

Rust `image` crate caveats:
- `image::imageops::grayscale` uses different luma coefficients/rounding than Pillow; a 1-value difference changes the threshold decision and breaks exact template matching → decode returns `None` → captcha falls back to manual solving (feature loss, not crash).
- The `png` crate handles fewer PNG color types than Pillow (palette, 16-bit, tRNS handling differ).
- Required action: replicate Pillow's `convert("L")` with the exact integer formula in Rust (or add a fixture-validated parity test over the recorded PNG corpus), and treat any decode miss as "manual captcha" by design.

### 3.2 HTML parsing — custom stdlib parser vs html5ever

- Evidence: `skillrack/htmlutil.py` uses a hand-rolled `HTMLParser` subclass with `_VOID_TAGS`, lowercased tag/attr names, `convert_charrefs=True`-like behavior via `html.parser`; parsers depend on `iter_nodes`, `rows_of`, etc.
- `scraper` (html5ever) normalizes tag soup, unclosed tags, script content, and attribute quoting differently. Silent divergence changes problem rows, buttons, and ViewState extraction.
- Required action: **keep the custom DOM parser** (it is deterministic and already tested); do not port HTML parsing to `scraper` unless a golden corpus proves byte-identical outputs. The blueprint's crate table should drop `scraper`.

### 3.3 XML partial responses — ET vs quick-xml

- Evidence: `skillrack/partial.py` `partial_updates` uses `xml.etree.ElementTree.fromstring` and `root.iter("update")`; malformed XML raises `PartialResponseError`.
- quick-xml is more lenient and has different iteration semantics. Required action: preserve ET's strictness or add a golden corpus of partial-response documents including malformed ones.

### 3.4 Text extraction

- Evidence: `skillrack/htmltext.py:html_to_text` is regex/heuristic-based (`<script>` strip, `<br>`/`</p>`→newline, tag strip, `unescape`).
- Any Rust text extractor (e.g., `scraper`'s text API) would change statement/summary output.
- Required action: keep the Python text extraction logic for parity, or port it with golden tests.

### 3.5 Stable bits

- Integer parsing (`int()`, `\d+` regex), `sha256` for archives, `datetime.now(UTC).isoformat()` in crawl output, JSON serialization: stable and reproducible.

---

## 4. Build & CI/CD Complexity

### 4.1 Pillow is the only compiled dependency in the core

- Evidence: `pyproject.toml` core deps: `httpx`, `inquirerpy`, `keyring`, `pillow`, `rich`; `pillow>=13.0.0` is a binary wheel.
- Consequence: no Pillow wheels for Android/iOS; the captcha auto-decode would be dead on mobile unless the Rust port (3.1) is mandatory. The blueprint must mark the Pillow path as desktop-only and the Rust captcha as the only mobile path.

### 4.2 TLS backend must be pinned to rustls

- Evidence: `uv.lock` contains no `openssl-sys`/`native-tls` entries today, but this is not a contract; `httpx` 0.29 / `httpcore` 1.0.9 default features resolve the TLS backend at lock time.
- Consequence: `reqwest` with default features may pull `native-tls` → `openssl-sys`, which breaks cross-compilation (Linux needs OpenSSL dev, Windows/macOS need toolchains).
- Required action: build the Rust HTTP stack with `reqwest` features `rustls-tls` (or `rustls-tls-webpki-roots`), i.e. pure Rust TLS. Verify with `cargo tree -i openssl-sys` per target.

### 4.3 keyring pulls platform native backends

- Evidence: `keyring` on Linux uses Secret Service (dbus/secret-service libs); macOS uses Security.framework; Windows uses Credential Locker.
- Not cross-compilable; route mobile to plugins (below).

### 4.4 No SQLite; no other native C dependencies

- Evidence: no sqlite anywhere in `uv.lock` or imports.
- Good: the Rust core needs no SQLite; keep it that way (state in memory / JSON via serde).

### 4.5 Cross-compile matrix reality

- macOS: needs Xcode toolchain; iOS: Xcode + signing; Android: NDK only if JNI is used.
- With pure-Rust deps (tokio, reqwest+rustls, image, png, serde, quick-xml/html5ever — if kept), **no NDK is required**. The blockers (Pillow, keyring, Playwright, updater subprocesses) must be excluded from mobile.
- Required action: define per-target Cargo `.cargo/config.toml` only if a crate needs a linker; otherwise rely on the Flutter toolchain.

---

## 5. Revised, Bulletproof Plan

### 5.1 Corrected architecture decisions (diffs to the original blueprint)

| Original plan | Red-team correction |
|---|---|
| Port HTML parsing to `scraper` | **Keep** the custom stdlib DOM parser (`skillrack/htmlutil.py`); port only with golden tests if ever changed |
| Use `quick-xml` for partial responses | Keep ET semantics (strict) or port with golden malformed-XML corpus |
| Keep Pillow as core dep | **Drop Pillow on mobile**; make the Rust captcha port mandatory for all targets (desktop too, for a single codebase) |
| keyring → Rust crates | Use platform secure-storage plugins on mobile; keep keyring only as desktop path |
| watch (Playwright) in the bridge | Exclude entirely from the GUI target; desktop-only CLI feature |
| updater subprocess machinery | Exclude from the GUI target; mobile uses store-managed updates |
| "scraper / quick-xml / serde / tar / zip crate replacements" | Only port what parity requires: `png` (decode), exact-luma replication for captcha, serde for JSON data contracts; skip scraper/quick-xml/tar/zip unless a golden corpus proves equivalence |
| Captcha PNG bytes across FFI | Pass a file path only (PNG already persisted by the existing captcha-store flow) |
| crawl → one giant result | Stream crawl events; page list results |

Chosen stack (unchanged): **Flutter + flutter_rust_bridge + Rust workspace**.

### 5.2 Directory structure (monorepo `code-deck/`)

```
code-deck/
  crates/
    core/            # domain models + error types (no I/O)
    http/           # reqwest (rustls-tls) + cookie_store, JSF form engine, paginator Ajax payloads, retry/backoff on tokio timers
    parsers/        # golden-tested ports of htmlutil DOM, partial.py XML, htmltext.py, regex extractors (or keep Python versions on desktop and Rust only where needed — see note)
    captcha/        # PNG decode + exact Pillow-parity luma + threshold + glyph template match
    crawl/          # catalogue crawler emitting events
    runtime/        # tokio runtime glue, cancellation token, PathProvider trait
  ui/                # Flutter app (Dart): lib/screens, lib/widgets
  ffig/              # generated flutter_rust_bridge bindings (build_runner)
  tests/golden/      # fixture corpus: captcha PNGs, problem HTML, partial-response XML, expected parse outputs
  tools/             # parity harness (Python vs Rust golden runner)
```

Note on parsers: because the Python parsers are the only behavior-defining implementation and are regex/heuristic heavy, the lowest-risk path is to **port them with a golden corpus** (each fixture: input HTML/XML → expected parsed structure). If that proves too costly, keep the parsers in Python and load them via a Python runtime on desktop only — but then mobile loses parser parity; the golden-corpus approach is the recommended default.

### 5.3 Data contracts (Rust structs; FRB stream definitions)

Core domain (all `Send + Sync + 'static`, serde `Serialize`/`Deserialize` for tests):

```
struct Account { id: String, username: String, display_name: Option<String> }
struct Credential { username: String, password: String }        // sensitive: route via secure storage, never in logs
struct ProblemSummary { program_id: i64, title: String, solved: bool, order: i64 }
struct ProblemDetail { program_id: i64, title: String, statement: String, time_limit_ms: i64,
                       captcha_path: Option<String>, captcha_answer: Option<i64> }
struct Language { value: String, label: String }
struct BlankField { name: String, template: String }
enum EditorKind { Free, Multifib }
struct EditorState { kind: EditorKind, languages: Vec<Language>, selected_language: Option<String>,
                     initial_code: String, blank_fields: Vec<BlankField>, run_button_id: String,
                     save_button_id: Option<String>, view_state: String }   // view_state stays opaque inside core
struct CaptchaChallenge { file_path: String, program_id: Option<i64> }
struct ListPage { items: Vec<ProblemSummary>, next_cursor: Option<i64> }
```

Opaque handles (the UI only ever sees these):
```
struct EditorHandle(u64)   // wraps EditorState + live form/viewstate state in Rust
struct ChallengeHandle(u64) // wraps CaptchaChallenge + saved PNG path
```

Async command surface (exactly the minimal set; watch/updater/credential-file removed):

```
login(credential: Credential) -> Account
logout() -> ()
status() -> Account?
list_levels() -> Vec<Level>
list_categories(level) -> Vec<Category>
list_tracks(level, category) -> Vec<Track>
list_sets(level, category, track) -> Vec<Set>
list_problems(level, category, track, set_index, page: Option<i64>) -> ListPage
get_problem(...) -> ProblemDetail
open_editor(...) -> Result<EditorHandle, CaptchaRequired>
submit_captcha(handle: ChallengeHandle, answer: i64) -> Result<EditorHandle, SolverError>
run_solution(editor: EditorHandle, code: Option<String>, blanks: Option<Vec<String>>,
              language: Option<String>, custom: Option<(String, String)>) -> impl Stream<Item = RunEvent>
solve_problem(...) -> Result<RunOutcome>
crawl_catalogue(levels, opts) -> impl Stream<Item = CrawlEvent)
fetch_solved(kind) -> Vec<SolvedRow>
leaderboard(board, page) -> ListPage
medals(opts) -> Vec<MedalRow>
mcq_reports() / mcq_detail(i) / code_reports() / code_summary(i)
score_analysis() / time_questions(mins, secs, recent)
```

Progress streams (required; these replace all `time.sleep` polling):

```
enum RunEvent { Polled(text: String), Terminal { text: String, success: bool }, Error(String) }
enum CrawlEvent {
  LevelStart { level: i64 },
  SetStart { title: String },
  SetDone { title: String },
  CapReached { what: String },
  Failed { message: String },
  Duplicate { program_id: i64 },
}
```

Image handling rule: the Rust core writes captcha PNGs into the injected app-container directory (path provider) and returns only `file_path`; the UI renders from that path. No image bytes cross the FFI.

### 5.4 Corrected phased plan

**Phase 0 — Freeze contract & build golden corpus (1–2 wks, no product code)**
- Snapshot real fixtures: captcha PNGs (several, including ones that decode and ones that must fall back), problem/catalogue HTML, partial-response XML (valid + malformed), expected parse outputs for every parser module.
- Freeze the FFI command list (the §5.3 surface) as a Dart/TS contract test.
- Exit gate: golden corpus runs green against the Python implementation; the contract list is fixed.

**Phase 1 — Core/CLI decoupling (2–3 wks)**
- Same split as before (core vs CLI), plus: inject a cancellation token and an async sleep function (tokio `sleep` on the Rust side) instead of `time.sleep`; make the watch/browser code a separately feature-gated desktop module (excluded from mobile targets).
- Exit gate: `import skillrack.core` works with zero CLI/UI deps; all existing tests pass.

**Phase 2 — Rust pure-algorithm port with parity gates (3–4 wks)**
- Port `captcha_bitmap.py` first: `png` crate decode + exact Pillow luma formula + 128 threshold + bbox/column-run logic + exact template match; gate = golden PNG fixtures (decode must match Python on every fixture, including the fallback cases).
- Port the parsers (`htmlutil`, `partial`, `htmltext`, regex extractors) with the golden corpus as the gate; keep strict XML error behavior.
- Exit gate: `cargo test` parity suite green on all host targets.

**Phase 3 — Rust HTTP/JSF core (4–6 wks)**
- `reqwest` with `rustls-tls` (verify: `cargo tree -i openssl-sys` empty per target); cookie persistence via `cookie_store` (port of the cookie-jar logic); JSF form engine, ViewState handling, paginator Ajax payloads, retry/backoff on tokio timers; crawl emits `CrawlEvent` stream.
- Credentials: desktop keeps the existing keyring/file backends; mobile uses Flutter Keychain/Keystore plugins via an injected credential adapter. Path handling via a `PathProvider` trait (desktop: existing config dirs; mobile: app container).
- Updater and watch are **not** ported here (desktop-only, feature-gated, excluded from the mobile build).
- Exit gate: every read-only flow reproduces the Python outputs on the golden corpus; live smoke on desktop.

**Phase 4 — FFI bridge (2–3 wks)**
- Generate flutter_rust_bridge bindings from the §5.3 contracts; opaque `EditorHandle`/`ChallengeHandle`; progress via `StreamSink` (tokio mpsc → Dart stream).
- Captcha images: Rust writes PNGs to the app container; UI receives paths only.
- Exit gate: Dart contract tests (list → detail → open editor → captcha submit → run stream → terminal result).

**Phase 5 — GUI application (6–10 wks)**
- Screens: Login/Status, Problem browser (level → category → track → set, paged), Problem detail, Editor (free-code + fill-in-blanks), Captcha dialog (image from path + numeric field), Run progress (stream-driven), Stats, Leaderboards, Medals, Profile.
- Code editor: Ace/Monaco (desktop) / `re_editor` or similar (mobile) — via the FFI `EditorState`.
- Watch and updater surfaces are absent on mobile by platform gating (Flutter `TargetPlatform` checks at the navigation level).

**Phase 6 — Packaging (3–4 wks)**
- Desktop: Windows (MSIX or onedir), macOS (notarized .app), Linux (AppImage/deb).
- Android: `flutter build apk/appbundle`; no NDK needed (pure-Rust deps).
- iOS: `flutter build ipa` via Xcode; store-managed updates only.
- Keep the Python CLI as a desktop-only reference; remove PyInstaller/updater from the mobile target.

### 5.5 Acceptance gates (must pass before any phase N+1)

1. Golden parity: Rust captcha/parser outputs equal Python outputs on the full fixture corpus (100 % match, no divergence).
2. No `openssl-sys`/`native-tls` in any mobile target (`cargo tree -i openssl-sys` empty).
3. No reference to Playwright, Pillow, keyring, subprocess, symlink, or `cmd /c` in mobile-gated code.
4. FFI contract tests green (Dart side).
5. Run/crawl flows emit progress via streams; no `time.sleep` in the FFI call path; cancellation token wired.

---

## Bottom line

The original plan was directionally right (Flutter + Rust, phased, FFI tokens) but had five systemic flaws: (1) it treated watch, the updater, Pillow, and keyring as portable when they are not; (2) it would have copied captcha PNG bytes and the whole crawl catalogue across FFI; (3) its captcha/HTML/XML ports had real parity risk that golden fixtures would have exposed immediately; (4) it ignored the blocking sleep/poll loops that freeze the UI; and (5) it proposed crate substitutions (scraper, quick-xml, tar, zip) that add parity risk without benefit. The revised plan in §5 removes those, makes the captcha port mandatory, gates desktop-only features behind platform flags, and defines explicit data contracts so the migration is testable.
