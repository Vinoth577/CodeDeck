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

The only approved direction is **Zinc Mono Ledger**. Its dark Practice frame is
the composition reference; the app opens to Practice. See
[`DESIGN-CONCEPT.md`](DESIGN-CONCEPT.md) and decision C19. No other visual
concept is an implementation target.

## Repository layout

```text
crates/{core,http,parsers,captcha,crawl,runtime}  Rust workspace
assets/corpus/                                    Offline problem corpus
ui/                                               Flutter app
ffig/                                             Generated Rust bridge
tests/golden/                                     Parity fixtures
tools/                                            Validation and CI scripts
```

## Local checks

Flutter SDK: `/home/karthi/flutter/bin`.

```sh
tools/ci.sh rust
tools/ci.sh python
tools/ci.sh flutter
tools/ci.sh ffig-freshness
```

The Linux UI loads the Rust bridge and searches the bundled corpus offline.
Bridge loaders for other targets remain future work. Live account actions stay
gated until their operation-specific implementation and approval exist.
