# AGENTS.md — CodeDeck

CodeDeck = cross-platform redesign of `skillrack-cli`: **Flutter UI + Rust core**
over `flutter_rust_bridge`. Targets: **Windows, Linux, macOS, Android, iOS**.
Execution is pure HTTP against the site's real editor; content works offline.

## Read order (token-saving)

1. `HANDOFF.md` — current state + next action only.
2. `DECISIONS.md` — authoritative decisions (A: conflicts, B: gaps, C: milestones).
3. The one relevant root brief for the task:
   - product/backend/screens → `FUNCTIONAL-BRIEF.md`
   - visual design → `DESIGN-CONCEPT.md` (selected Zinc Mono Ledger)

For visual work, use only the current design brief below. The brief names the
approved reference frame.

## Document map (authority order)

| Path | Role |
|---|---|
| `DECISIONS.md` | **Authoritative** on every conflict |
| `FUNCTIONAL-BRIEF.md` | Living functional contract (screens, behaviour, capability honesty) |
| `DESIGN-CONCEPT.md` | Selected visual system (Zinc Mono Ledger) and Figma reference |
| `HANDOFF.md` | State handoff; never a source of rules |

One map per audience: `AGENTS.md` (agents), `README.md` (humans),
`DECISIONS.md` (authority), `HANDOFF.md` (state).

## Golden rules

1. One step at a time; ~90–99% verified before advancing.
2. Evidence over assumption — verify in code/live probe before claiming.
3. No secrets in repo/chat/commits (passwords, cookies, tokens).
4. Ask before destructive/irreversible actions (deleting, submitting a real
   solution, changing account state).
5. Small honest docs; include payloads/ids needed to redo the work.
6. Don't dump everything in AGENTS.md: rules + pointers here, detail in docs.
7. `DECISIONS.md` wins when documents disagree; record a decision there
   instead of re-litigating it in chat.
8. **No watch/browser/Playwright on any platform** (decided) — never
   reintroduce it.
9. **Keep visual and product scope separate:** follow the Practice frame linked
   from `DESIGN-CONCEPT.md` for appearance. `FUNCTIONAL-BRIEF.md` owns screens,
   routes, and navigation. Do not copy mockup-only destinations into the app.
10. **Check implementation state before claiming UI work:** no Flutter UI is
    currently checked in (`DECISIONS.md` C21); bridge/FFI wiring does not change
    screen design. When the fresh UI is rebuilt, verify the launch destination
    and screen in code against the approved contract.
11. **UI integration:** fresh UI work must follow the screen/navigation scope
    in `DECISIONS.md` Section C and `FUNCTIONAL-BRIEF.md`. Do not add live
    account actions without their operation-specific implementation and
    approval.
12. **Generated code is disposable:** never hand-edit `ffig/`; regenerate with
    `tools/generate_bridge.sh` and verify the diff.
13. **Every new invariant gets a sensor** in the same change when it can be
    checked mechanically. A prose rule the agent keeps breaking gets promoted
    to a test, linter rule or CI gate.
14. **One fact, one owner:** link to `DECISIONS.md` instead of repeating a
    decision; never let docs and code drift silently.
15. **Keep context small:** read the one relevant doc, not the whole corpus.
    Leave a receipt (changed, checks run/skipped, next step) in `HANDOFF.md`.
16. **Keep code small and organized:** respect the size ceilings and folder
    layout in *Size and organization* below; split by concern instead of
    growing a mega-file.
17. **Commit after every change:** no completed change stays uncommitted.
    Stage only the files that change belongs to (never sweep in unrelated
    work), use a short conventional subject (`docs:`, `feat(ui):`,
    `fix(cli):`), and keep the message about the change, not the chat.

## Architecture (short)

- Monorepo: `crates/{core,http,parsers,captcha,crawl,runtime,site,fs}`, future
  `ui/` (Flutter; removed for fresh start per C21), `frontend/` (Python
  companion for the `codedeck-skillrack` CLI), `ffig/` (generated bindings),
  `tests/golden/`, `tools/` (parity harness).
- Three planes: **content** (local corpus + HTTPS refresh), **execution** (HTTP
  JSF flow to the site editor), **captcha** (bitmap decoder, path-only across FFI).
- Long work = event streams (`RunEvent`, `CrawlEvent`, `SyncEvent`, `JobEvent`)
  with cancellation tokens; no blocking sleeps in the FFI path.
- Mobile gate: no subprocess, symlink, `keyring`, Playwright or Pillow; pure-Rust
  deps; `reqwest` with `rustls-tls` only (no `openssl-sys`/`native-tls`).
- Storage: JSON → `redb` (pure Rust). SQLite is not used.

## Code quality

- **Rust:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`.
  No dead code; errors as types (`thiserror`), no `unwrap`/`expect` on fallible
  paths; no one-use wrapper layers.
- **Flutter/Dart:** `dart format`, `flutter analyze`, `flutter test`. Widgets
  split by concern; no mega-files.
- **Python (reference CLI / scripts):** `uvx ruff check`, `uvx vulture`, tests.
- No duplicate boilerplate; centralize brittle ids/URLs/timeouts as named
  constants (never change live-verified values); never swallow exceptions
  silently; ≤ ~100 cols; one statement per line.

## Size and organization

- **File ceiling ≤ 250 lines; function ceiling ≤ 60 lines** (approximate, not
  targets). Split by concern before crossing them — one module per
  responsibility; don't grow a mega-file and don't dump everything in one file.
- Exempt: generated code (`ffig/`, `crates/runtime/src/frb_generated.rs`) —
  never hand-split it.
- Existing oversized files are legacy debt: split them when the task next
  touches them; don't add more to them.
- Folders mirror the planes and concerns (`crates/<crate>/src/<concern>.rs`,
  `tools/<tool>.<ext>`, `tests/golden/<area>/`); no dumping grounds
  (`utils.rs`, `misc/`, `helpers.*`). Reuse an existing concern-owned module
  before creating a new file.

## Harness (guides and sensors)

- **Guides (before acting):** this file, `DECISIONS.md`, the design contract,
  typed crate APIs, the mobile gate.
- **Sensors (after acting):** run the relevant subcommand in `tools/ci.sh`:
  `rust`, `python`, `ffig`, or `ffig-freshness`. GitHub Actions runs all four.
- The UI navigation-scope sensor was removed with the UI (C21); restore it when
  fresh Flutter UI navigation exists, mapping each destination to its
  `FUNCTIONAL-BRIEF.md` screen section.
- **Remaining host gap:** Windows, macOS, iOS, and Android builds still need
  matching toolchains or hosted runners; Linux CI does not prove those builds.
- Sensors should be quiet on success and verbose on failure: print the failing
  test, the location and the fix, not just "failed".

## Self-improving harness loop

Run this when a task fails, repeats, or the harness itself is the work. Do not
edit rules or memory before the diagnosis is written.

1. **Diagnose.** Inspect the task, the failure, the diff and the existing rules.
   Name 1–3 root causes and label each: prompt ambiguity, missing context, or
   tool/harness gap.
2. **Minimal patch.** The smallest change to a rule, doc or helper that fixes
   those causes. Reject speculative rewrites and checks with no concrete
   failure mode.
3. **Verification gate.** State the exact command or evidence that proves the
   change helped without regressing. Use the cheapest sensor that covers it:
   `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D
   warnings && cargo test --workspace`, `flutter test && flutter analyze`,
   `python tools/test_parity.py`, or a read-only probe.
4. **Memory promotion.** Only when the same failure repeats: add one concise
   rule to this file (or a sensor), and prune a rule that no longer earns its
   place. Keep long research out of default context.
5. **Stop condition.** If confidence is still low or a test fails for an
   unknown reason, report the exact blocker and the evidence. Do not guess.

## Working loop

1. Read `HANDOFF.md` + the one relevant area doc.
2. Probe/verify (read-only first).
3. Plan the bounded change; say what is out of scope.
4. Update the spec/doc with evidence before or with the code.
5. Implement + offline tests; run the cheap sensors.
6. Live-verify read-only before any mutating run (needs approval).
7. Record the receipt: changed, checks run/skipped, unresolved, next step.
8. Commit the step (golden rule 17); never leave it uncommitted.
9. Report; wait for confirmation before the next area.
