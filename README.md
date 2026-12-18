# CodeDeck — Planning Corpus

Plans and notes for **CodeDeck**: the cross-platform redesign of `skillrack-cli`
(Flutter + Rust; targets: Windows, Linux, macOS, Android, iOS).

## Read order

1. **`HANDOFF.md`** — current state + next action only.
2. **`DECISIONS.md`** — authoritative decisions (Section A: conflicts; Section B: gaps).
   If any document disagrees with it, this one wins.
3. **`docs/design/ui-ux-plan.md`** — living design plan: Swiss Console aesthetic, tokens,
   components, 13 screens, Product API contract, workspace layout, phasing impact.
4. **Historical audit artifacts** (background only, superseded where the above differ):
   `docs/audits/migration-blueprint.md` → `docs/audits/red-team-review.md` → `docs/audits/red-team-summary.md`.

## Files

| File | Role | Status |
|---|---|---|
| `AGENTS.md` | Agent rules + project map | Rules |
| `HANDOFF.md` | Current state + next action | State |
| `DECISIONS.md` | Decision log: A1–A5 conflicts, B1–B10 gaps, C1–C17 milestone/scope clarifications | **Authoritative** |
| `docs/design/ui-ux-plan.md` | UI/UX + product/backend contract | **Living** |
| `docs/milestones/M0-AUDIT.md` | M0 baseline audit, harness contract, and gate evidence | Complete |
| `docs/milestones/M1-VALIDATION.md` | M1 captcha API, privacy review, parity results, and limitations | Complete |
| `docs/milestones/M2-VALIDATION.md` | M2 shared parser API, fixtures, parity results, and limitations | Complete |
| `docs/milestones/M3-VALIDATION.md` | M3 HTTP/JSF API, safety boundary, mock tests, and limitations | Complete |
| `docs/milestones/M4-VALIDATION.md` | M4 content model, bundled corpus, search and refresh contract, parity results | Complete |
| `docs/milestones/M5-VALIDATION.md` | M5 local-state models, JSON repository, status-aware search, and limits | Complete |
| `docs/milestones/M6-VALIDATION.md` | M6 job registry, typed event streams, credential/session boundary, and limits | Complete |
| `docs/milestones/M7-VALIDATION.md` | M7 Product API, safe errors, path-only captcha boundary, and limits | Complete |
| `docs/milestones/M8-VALIDATION.md` | M8 Linux build, dependency/platform audit, parity evidence, and cross-platform gaps | Complete |
| `docs/milestones/M9-VALIDATION.md` | M9 pinned FRB bindings, isolated Dart analysis, Linux link, and integration gaps | Complete |
| `tools/RUST-CLI.md` | Flag-only Rust validation CLI, local use and live-testing boundary | Complete |
| `docs/audits/migration-blueprint.md` | First migration blueprint (modules, targets, phases) | Historical |
| `docs/audits/red-team-review.md` | Full audit of the blueprint against the code | Historical |
| `docs/audits/red-team-summary.md` | Short summary of the red-team review | Historical |

## Repository layout (implemented scaffold)

```
crates/{core,http,parsers,captcha,crawl,runtime}  # Rust workspace (codedeck-*)
assets/corpus/                                    # bundled offline corpus
ui/                                               # Flutter app (5 platforms)
ffig/                                             # generated flutter_rust_bridge bindings
tests/golden/                                     # captcha + parser + search fixtures
tools/                                            # Python↔Rust parity + corpus tools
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
