# CodeDeck — Planning Corpus

Plans and notes for **CodeDeck**: the cross-platform redesign of `skillrack-cli`
(Flutter + Rust; targets: Windows, Linux, macOS, Android, iOS).

## Read order

1. **`HANDOFF.md`** — current state + next action only.
2. **`DECISIONS.md`** — authoritative decisions (Section A: conflicts; Section B: gaps).
   If any document disagrees with it, this one wins.
3. **`ui-ux-plan.md`** — living design plan: Swiss Console aesthetic, tokens,
   components, 13 screens, Product API contract, workspace layout, phasing impact.
4. **Historical audit artifacts** (background only, superseded where the above differ):
   `migration-blueprint.md` → `red-team-review.md` → `red-team-summary.md`.

## Files

| File | Role | Status |
|---|---|---|
| `AGENTS.md` | Agent rules + project map | Rules |
| `HANDOFF.md` | Current state + next action | State |
| `DECISIONS.md` | Decision log: A1–A5 conflicts, B1–B10 gaps, C1–C8 milestone/scope clarifications | **Authoritative** |
| `ui-ux-plan.md` | UI/UX + product/backend contract | **Living** |
| `migration-blueprint.md` | First migration blueprint (modules, targets, phases) | Historical |
| `red-team-review.md` | Full audit of the blueprint against the code | Historical |
| `red-team-summary.md` | Short summary of the red-team review | Historical |

## Repository layout (implemented scaffold)

```
crates/{core,http,parsers,captcha,crawl,runtime}  # Rust workspace (codedeck-*)
ui/                                               # Flutter app (5 platforms)
ffig/                                             # generated flutter_rust_bridge bindings
tests/golden/                                     # captcha + parser fixtures
tools/                                            # Python↔Rust parity harness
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
- UI: zero blur/glass/shadow (Swiss Console), one green accent.
- Execution is HTTP against the site's real editor; content works offline.
