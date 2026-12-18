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

run_flutter() {
    local flutter_bin dart_bin
    flutter_bin="$(resolve_flutter)"
    dart_bin="$(dirname "$flutter_bin")/dart"

    python3 tools/check_ui_navigation_scope.py

    (
        cd ui
        "$flutter_bin" pub get
        "$flutter_bin" test
        "$flutter_bin" analyze
        "$flutter_bin" build linux --debug
        "$dart_bin" run tool/bridge_smoke.dart \
            build/linux/x64/debug/bundle/lib/libcodedeck_runtime.so
    )

    (
        cd ffig
        "$dart_bin" pub get
        "$dart_bin" analyze
    )
}

run_ffig_freshness() {
    tools/check_bridge_freshness.sh
}

case "${1:-all}" in
    rust)
        run_rust
        ;;
    python)
        run_python
        ;;
    flutter)
        run_flutter
        ;;
    ffig-freshness)
        run_ffig_freshness
        ;;
    all)
        run_rust
        run_python
        run_flutter
        run_ffig_freshness
        ;;
    *)
        echo "usage: $0 [rust|python|flutter|ffig-freshness|all]" >&2
        exit 2
        ;;
esac
