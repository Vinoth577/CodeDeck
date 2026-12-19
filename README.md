# CodeDeck

CodeDeck is a cross-platform Flutter app with a Rust core, designed around
offline coding practice and direct HTTP integration with the SkillRack editor.
Targets: Windows, Linux, macOS, Android, and iOS.

## Project guide

| File | Purpose |
|---|---|
| `AGENTS.md` | Rules and repository map for AI agents |
| `HANDOFF.md` | Current state, verification, blockers, and next action |
| `DECISIONS.md` | Authoritative decisions and milestone scope |
| `FUNCTIONAL-BRIEF.md` | Product behavior and capability contract |
| `DESIGN-CONCEPT.md` | The sole active visual contract and approved Figma frame |

For a task, read `HANDOFF.md`, then `DECISIONS.md`, then only the relevant
functional or visual brief. For visual work, `DESIGN-CONCEPT.md` is the active
design contract.

## Design direction

The only approved visual direction is **Zinc Mono Ledger**. The dark Practice
frame is its approved Figma reference. Home composition follows the user's
rough draft as captured in decision C22. See [`DESIGN-CONCEPT.md`](DESIGN-CONCEPT.md)
and `DECISIONS.md`; no other visual concept is an implementation target.

## Repository layout

```text
crates/{core,http,parsers,captcha,crawl,runtime}  Rust workspace
assets/corpus/                                    Offline problem corpus
ffig/                                             Generated Rust bridge
tests/golden/                                     Parity fixtures
tools/                                            Validation and CI scripts
```

The fresh Flutter `ui/` foundation is under `ui/`; it currently contains the
design system and shared background. The next slice is the app shell and Home
only, per `DECISIONS.md` C22.

## Local checks

Dart (from the Flutter SDK at `/home/karthi/flutter/bin`) is required for the
bridge check.

```sh
tools/ci.sh rust
tools/ci.sh python
tools/ci.sh ffig
tools/ci.sh ffig-freshness
```

The generated Rust bridge in `ffig/` remains checked in and analyzed. Live
account actions stay gated until their operation-specific implementation and
approval exist.
