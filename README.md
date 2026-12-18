# CodeDeck — Planning Corpus

Plans and notes for **CodeDeck**: the cross-platform redesign of `skillrack-cli`
(Flutter + Rust; targets: Windows, Linux, macOS, Android, iOS).

## Read order

1. **`HANDOFF.md`** — current state + next action only.
2. **`DECISIONS.md`** — authoritative decisions (Section A: conflicts; Section B: gaps;
   Section C: milestones). If any document disagrees with it, this one wins.
3. The one relevant brief: `FUNCTIONAL-BRIEF.md` for the product contract,
   `DESIGN-CONCEPT.md` for the visual concept.

## Files

| File | Role | Status |
|---|---|---|
| `AGENTS.md` | Agent rules + project map | Rules |
| `HANDOFF.md` | Current state + next action | State |
| `DECISIONS.md` | Decision log: A1–A5 conflicts, B1–B10 gaps, C1–C19 milestone/scope clarifications | **Authoritative** |
| `FUNCTIONAL-BRIEF.md` | Functional contract: screens, behaviour, data model, capability honesty (NOW/PARTIAL/GATED) | **Living** |
| `DESIGN-CONCEPT.md` | Selected visual system: Zinc Mono Ledger, with approved Figma Practice reference | **Living** |
| `tools/RUST-CLI.md` | Flag-only Rust validation CLI, local use and live-testing boundary | Complete |

## Repository layout (implemented scaffold)

```
crates/{core,http,parsers,captcha,crawl,runtime}  # Rust workspace (codedeck-*)
assets/corpus/                                    # bundled offline corpus
ui/                                               # Flutter app (5 platforms)
ffig/                                             # generated flutter_rust_bridge bindings
tests/golden/                                     # captcha + parser + search fixtures
tools/                                            # Python↔Rust parity + corpus tools
FUNCTIONAL-BRIEF.md, DESIGN-CONCEPT.md            # product + visual contracts (repo root)
```

Baseline (verified): `cargo test --workspace` + `clippy -D warnings`;
`cd ui && flutter test && flutter analyze && flutter build linux --debug`.
Flutter SDK lives at `/home/karthi/flutter/bin` on this machine.

## Key external sources (read-only)

- `~/Projects/skillrack-cli` — current CLI + scraping core (`docs/` has per-area site notes).
- `~/Projects/skillrack-solutions` — 938 statements + 1238 solutions; synced into the app.
- `~/Projects/skillrack-captcha-solver` — deterministic bitmap captcha decoder.

## Ground rules (already decided)

- One source of truth: on disagreement, `DECISIONS.md` wins.
- Watch/browser/Playwright: dropped on **every** platform.
- UI: selected Zinc Mono Ledger per `DESIGN-CONCEPT.md` and Figma page 01 —
  monochrome zinc structure, colour only for status. M10 is the approved first
  Flutter integration slice. (The former `docs/` tree — design plans, milestone
  evidence, audits, harness, research — was removed 2026-12-18 at maintainer
  request and distilled into the two briefs above; summaries remain in
  `HANDOFF.md` / `DECISIONS.md`.)
- Execution is HTTP against the site's real editor; content works offline.
