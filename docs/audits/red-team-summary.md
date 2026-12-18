# Red-Team Review — Summary

> **Status: historical audit artifact.** Kept for background; superseded where
> `DECISIONS.md` or `../design/ui-ux-plan.md` disagree. Full report: `red-team-review.md`.

Full report: `red-team-review.md` (same directory).

## Key findings

1. **Mobile blockers (hard):**
   - Playwright/watch cannot ship on iOS/Android (`skillrack/watch/worker.py:42`, `:66`).
   - Updater is desktop-only: `cmd /c rmdir`, `cmd /c mklink /J` (`skillrack/updater/layout.py:103-111`), `subprocess.run([exe, "--version"])` (`stage.py:53`), symlink creation (`layout.py:130`), `os.readlink` (`layout.py:80`).
   - Desktop config paths (`%APPDATA%`, `~/Library/Application Support`, XDG) and cwd writes (`captcha-shots`) don't exist in mobile sandboxes (`skillrack/config.py:31-47`, `skillrack/solver/captcha_store.py`).
   - No `keyring` backend on mobile; file fallback stores a plaintext password in the app container.

2. **FFI/serialization fixes needed:**
   - Captcha PNG bytes must not cross FFI — pass a file path only (PNGs are already persisted by the existing captcha-store flow).
   - Crawl catalogue must be streamed as events (`CrawlEvent`), not one giant dict; list APIs need paged cursors.
   - Convert `dict[str,str]` form/ViewState data to typed structs; use opaque handles for Editor/Challenge.
   - Blocking loops (`time.sleep` poll in `run.py`, retry sleeps in `nav.py`, `_replace` retries in `config.py`) would freeze the UI — move to tokio timers with cancellation tokens.

3. **Algorithmic parity risks:**
   - Captcha port must replicate Pillow's `convert("L")` luma coefficients/rounding, the 128 threshold LUT, bottom-band crop, and exact byte template matching; any miss falls back to manual captcha.
   - Keep the custom stdlib HTML parser (html5ever `scraper` normalizes differently).
   - Preserve ET strictness for partial-response XML; keep `html_to_text` heuristics.

4. **Build/CI:**
   - Pillow is the only compiled core dep → no Android/iOS wheels; Rust captcha port mandatory for all targets.
   - Pin `reqwest` to `rustls-tls`; verify no `openssl-sys` per target.
   - No SQLite anywhere; pure-Rust deps → no NDK needed.

## Revised plan (summary)

- Architecture unchanged: Flutter + flutter_rust_bridge + Rust workspace.
- Monorepo: `crates/{core,http,parsers,captcha,crawl,runtime}`, `ui/` (Flutter), `ffig/` (generated bindings), `tests/golden/` (fixture corpus), `tools/` (parity harness).
- Data contracts: typed structs; opaque `EditorHandle`/`ChallengeHandle`; `RunEvent`/`CrawlEvent` streams; captcha by path only.
- Corrected phases: Phase 0 freeze contract + golden corpus → Phase 1 core/CLI decoupling (add cancellation tokens, async sleep) → Phase 2 Rust pure-algorithm port (captcha first, parsers with golden tests) → Phase 3 Rust HTTP/JSF core (reqwest rustls-tls, cookie store, PathProvider; no keyring/Playwright/updater on mobile) → Phase 4 FFI wiring (StreamSink progress) → Phase 5 GUI screens on all 5 targets → Phase 6 packaging (store-managed updates on mobile, desktop: MSIX/notarized macOS/AppImage).
- Acceptance gates before proceeding: 100% golden parity, no `openssl-sys`/`native-tls` in mobile targets, no Playwright/Pillow/keyring/subprocess/symlink references in mobile-gated code.

Full details, evidence citations, and corrected plans are in `red-team-review.md`.
