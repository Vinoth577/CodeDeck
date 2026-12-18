#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
generator="${FRB_CODEGEN:-flutter_rust_bridge_codegen}"
expander="cargo-expand"

if ! command -v "$generator" >/dev/null 2>&1; then
    echo "flutter_rust_bridge_codegen 2.13.0 is required" >&2
    exit 1
fi

version="$($generator --version)"
if [[ "$version" != *"2.13.0"* ]]; then
    echo "expected flutter_rust_bridge_codegen 2.13.0; found: $version" >&2
    exit 1
fi

if ! command -v "$expander" >/dev/null 2>&1; then
    echo "cargo-expand 1.0.130 is required and must be on PATH" >&2
    exit 1
fi

expand_version="$("$expander" --version)"
if [[ "$expand_version" != "cargo-expand 1.0.130" ]]; then
    echo "expected cargo-expand 1.0.130; found: $expand_version" >&2
    exit 1
fi

cd "$repo_root"
"$generator" generate --config-file flutter_rust_bridge.yaml
