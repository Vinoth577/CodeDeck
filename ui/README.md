# CodeDeck UI

Flutter app for CodeDeck (Windows, Linux, macOS, Android, iOS).

**Current state:** Zinc Mono Ledger foundation plus the first responsive Home
slice (shell, navigation, header, stats, streak calendar, challenge state, and
continue-practice empty state). Challenge data and other pages are not wired.

Run from this directory with the Flutter SDK on `PATH` (`/home/karthi/flutter/bin`)
or via the full path:

```sh
flutter pub get
flutter analyze
flutter test
flutter run -d linux
```

Windows (native, PowerShell; needs the Flutter SDK on `PATH`, Visual Studio
Build Tools with the "Desktop development with C++" workload, and Developer
Mode enabled for `pub get` symlinks). The `windows/` scaffold is committed,
so no `flutter create` step is needed:

```powershell
cd ui
flutter pub get
flutter run -d windows
```

Sensors: `../../tools/ci.sh ui` runs pub get, format check, analyze, and tests.

Headless background previews (desktop + phone, dark + light PNGs):

```sh
PREVIEW_DIR=/tmp/codedeck-preview flutter test tool/render_preview_test.dart
```

Contracts: `../../FUNCTIONAL-BRIEF.md` (screens/routes),
`../../DESIGN-CONCEPT.md` (Zinc Mono Ledger tokens, background, typography),
`../../DECISIONS.md` (C19–C22, M10). Fonts are bundled under `assets/fonts/`
(Geist, JetBrains Mono, OFL licenses). Bridge wiring remains future work.

Per-screen UX/behavior specs and AI prompt templates: [`specs/README.md`](specs/README.md).
