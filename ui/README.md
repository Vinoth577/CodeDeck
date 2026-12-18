# CodeDeck UI

Flutter app for CodeDeck (Windows, Linux, macOS, Android, iOS).
Run from this directory with Flutter SDK on `PATH` (`/home/karthi/flutter/bin`)
or via the full path:

```sh
flutter pub get
flutter test
flutter analyze
flutter run -d linux
```

Functional screen contract: `../../FUNCTIONAL-BRIEF.md`. Visual concept
(selected Zinc Mono Ledger): `../../DESIGN-CONCEPT.md`; approved Figma
Practice reference: https://www.figma.com/design/SPlD8AMcI2Kt2ht6av6ify?node-id=2-30.
The Linux UI now uses this design, with Practice as the launch screen. The first
integration slice is M10 in Section C of `../../DECISIONS.md`; C19 records the
selected visual direction. Local corpus search is connected through the
generated bridge dependency. Linux builds bundle and initialize the Rust
runtime. Other native target loaders are not wired yet. Gated account actions
remain unavailable until their backend implementation is approved.
