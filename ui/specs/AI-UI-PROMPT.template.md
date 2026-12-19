# AI UI implementation prompt template

> Copy/paste this when asking an AI to implement a UI spec. Fill the placeholders.
> The goal is to prevent "tokens right, UX wrong" by forcing scope, read-back, and verification.

---

## Prompt

You are implementing a Flutter UI slice for CodeDeck (Flutter + Rust). Work one slice at a time.

### Read first (do not skip)

- `AGENTS.md`
- `DECISIONS.md` (authoritative on conflicts)
- `FUNCTIONAL-BRIEF.md` (product scope/routes/capability rules)
- `DESIGN-CONCEPT.md` (Zinc Mono Ledger visual tokens/system)
- Screen spec: `<ui/specs/<screen>-spec.md>`
- Reference image/frame: `<attach rough_drafts_ui/...png or Figma node link>`

### Task

Implement only this slice:

- **Screen/component:** `<name>`
- **Spec section(s):** `<which component/state/interaction>`
- **Goal:** `<one sentence>`

### Hard constraints

- Follow the spec exactly. If the spec is missing a detail needed to implement, stop and ask; do not guess.
- Keep visual tokens/fonts/colors from `DESIGN-CONCEPT.md` / existing `ui/lib/design/*`. No new colors, fonts, gradients, glow, or decorative shadows.
- No fake/sample account data. Unknown values stay `unknown` or an explicit placeholder.
- Do not add routes/screens/controls outside the spec and `FUNCTIONAL-BRIEF.md`.
- Keep changes small and organized; avoid mega-files.

### Required before coding (read-back plan)

Reply with a short plan before editing code:

1. Files you will change/create.
2. Widget/layout changes (map to spec items).
3. States/interactions you will implement now.
4. What you will NOT change (out of scope).
5. How you will verify (tests/render).

Wait for confirmation if anything is ambiguous.

### Implement

- Make the smallest change that satisfies the spec slice.
- Reuse existing widgets/tokens; extract widgets by concern when a file grows.
- Handle the states named in the spec (empty/loading/populated/unknown/error/disabled) — do not leave implicit defaults.

### Verify (required)

Run and report results:

```sh
cd ui
flutter analyze
flutter test
PREVIEW_DIR=/tmp/opencode/codedeck-preview flutter test tool/render_preview_test.dart
```

If a check cannot run, say exactly why.

### Report

- What changed (files + behavior).
- Which acceptance checks from the spec pass.
- Checks run / skipped (with reason).
- What is still TBD / next slice.
- Attach or point to rendered preview PNGs for review.

## Notes for the human writing the prompt

- Attach the rough draft/Figma screenshot; annotate key areas if possible ("1=this card contains 2+3").
- Ask for one slice, not the whole app.
- If the AI gets it wrong, fix the spec (add the missing state/constraint), then re-run — don't only re-prompt.