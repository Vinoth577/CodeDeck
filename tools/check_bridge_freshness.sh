#!/usr/bin/env bash
# Regenerate the bridge in a scratch copy and fail if checked-in output differs.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/codedeck-ffig.XXXXXX")"
trap 'rm -rf "$tmp_dir"' EXIT

# Reuse the build cache so the scratch copy does not rebuild every dependency.
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    export CARGO_TARGET_DIR="$repo_root/target"
fi

tar -C "$repo_root" \
    --exclude='./.git' \
    --exclude='./target' \
    --exclude='./logs' \
    --exclude='./.ruff_cache' \
    --exclude='./ui/build' \
    --exclude='./ui/.dart_tool' \
    --exclude='*/__pycache__' \
    -cf - . | tar -C "$tmp_dir" -xf -

if ! "$tmp_dir/tools/generate_bridge.sh" >"$tmp_dir/generate.log" 2>&1; then
    cat "$tmp_dir/generate.log" >&2
    exit 1
fi

status=0
while IFS= read -r path; do
    if [[ ! -e "$tmp_dir/$path" ]]; then
        echo "missing generated output: $path" >&2
        status=1
        continue
    fi
    if ! diff -ru "$repo_root/$path" "$tmp_dir/$path"; then
        echo "stale generated output: $path; run tools/generate_bridge.sh" >&2
        status=1
    fi
done <<'PATHS'
crates/runtime/src/frb_generated.rs
ffig/lib/src/rust
PATHS

exit "$status"
