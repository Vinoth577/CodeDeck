#!/usr/bin/env bash
# Shared sensor suite for local use and CI.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

run_rust() {
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
}

run_python() {
    python3 -m unittest discover -s tools -p 'test_*.py'
    python3 tools/parity.py audit
    PYTHONPATH=frontend python3 -m unittest discover -s frontend/tests -p 'test_*.py'
}

resolve_dart() {
    if [[ -n "${DART_BIN:-}" ]]; then
        printf '%s\n' "$DART_BIN"
    elif command -v dart >/dev/null 2>&1; then
        command -v dart
    elif [[ -x "$HOME/flutter/bin/dart" ]]; then
        printf '%s\n' "$HOME/flutter/bin/dart"
    else
        echo "dart not found; set DART_BIN" >&2
        return 1
    fi
}

run_ffig() {
    local dart_bin
    dart_bin="$(resolve_dart)"

    (
        cd ffig
        "$dart_bin" pub get
        "$dart_bin" analyze
    )
}

run_ffig_freshness() {
    tools/check_bridge_freshness.sh
}

resolve_flutter() {
    if [[ -n "${FLUTTER_BIN:-}" ]]; then
        printf '%s\n' "$FLUTTER_BIN"
    elif command -v flutter >/dev/null 2>&1; then
        command -v flutter
    elif [[ -x "$HOME/flutter/bin/flutter" ]]; then
        printf '%s\n' "$HOME/flutter/bin/flutter"
    else
        echo "flutter not found; set FLUTTER_BIN" >&2
        return 1
    fi
}

run_ui() {
    local flutter_bin dart_bin
    flutter_bin="$(resolve_flutter)"
    dart_bin="$(resolve_dart)"

    (
        cd ui
        "$flutter_bin" pub get
        "$dart_bin" format --output=none --set-exit-if-changed lib test tool
        "$flutter_bin" analyze
        "$flutter_bin" test
    )
}

case "${1:-all}" in
    rust)
        run_rust
        ;;
    python)
        run_python
        ;;
    ffig)
        run_ffig
        ;;
    ffig-freshness)
        run_ffig_freshness
        ;;
    ui)
        run_ui
        ;;
    all)
        run_rust
        run_python
        run_ffig
        run_ffig_freshness
        run_ui
        ;;
    *)
        echo "usage: $0 [rust|python|ffig|ffig-freshness|ui|all]" >&2
        exit 2
        ;;
esac
