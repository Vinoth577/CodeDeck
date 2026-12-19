# UI design specs

Use this folder for **per-screen UX/behavior specs** that an AI agent (or a
human) can implement and verify. This is the missing layer between visual tokens
and code.

## What goes where (one fact, one owner)

- `../../DESIGN-CONCEPT.md` — visual system/tokens (Zinc Mono Ledger). Do not
  restate tokens here.
- `../../FUNCTIONAL-BRIEF.md` — product scope, routes, data, offline/capability
  rules. Do not invent routes/screens here.
- `../../DECISIONS.md` — authoritative decisions/conflicts (C19–C22, etc.).
- `ui/specs/*.md` — **screen behavior specs**: layout, states, interactions,
  content rules, acceptance checks. One file per screen/slice.

## Workflow

1. Copy `SCREEN-SPEC.template.md` to `<screen>-spec.md` (e.g. `home-spec.md`).
2. Fill every section. Attach/reference the rough draft (`rough_drafts_ui/`) and
   the Figma node. Mark unknowns as `TBD` (do not guess).
3. When asking an AI to implement, use `AI-UI-PROMPT.template.md` and paste the
   spec + image/node link.
4. Implement one slice at a time. Verify with:
   - rendered preview: `PREVIEW_DIR=/tmp/codedeck-preview flutter test tool/render_preview_test.dart`
   - checks: `flutter analyze` and `flutter test` (or `../../tools/ci.sh ui`)
5. After review, update the spec’s “Status” and note evidence in `HANDOFF.md`.

## Naming

- `home-spec.md` — screen spec
- `practice-problem-row-spec.md` — component/slice spec
- keep names specific; avoid `misc`/`new`/`final`.
