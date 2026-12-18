#!/usr/bin/env python3
"""Emit frozen-corpus Python difflib rankings for offline search parity."""

from __future__ import annotations

import argparse
import importlib.util
import json
import sys
from pathlib import Path
from typing import Any


def load_reference(reference_root: Path) -> Any:
    script = reference_root / "scripts" / "query_problems.py"
    spec = importlib.util.spec_from_file_location("reference_query_problems", script)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load Python oracle at {script}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    # Pin this adapter to the committed difflib baseline even if the environment
    # happens to have optional rapidfuzz installed.
    sys.modules["rapidfuzz"] = None
    return module


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-root", type=Path, required=True)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args()
    reference = load_reference(args.reference_root.resolve())
    problems = reference.build_index(use_cache=False)
    manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
    for fixture in manifest["fixtures"]:
        request = json.loads(
            (args.manifest.parent / fixture["input"]).read_text(encoding="utf-8")
        )
        page = request["page"]
        offset = page["page"] * page["page_size"]
        rows = reference.search(
            problems,
            fuzzy=request["query"],
            limit=offset + page["page_size"],
        )
        value = [row["id"] for row in rows[offset : offset + page["page_size"]]]
        print(json.dumps({"id": fixture["id"], "value": value}, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
